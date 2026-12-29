//! Particle tasks with gameplay callbacks run at 23000, followed by
//! their projectile hit tasks at 23001. Equal priority runs newest first.
mod animation;
use crate::{
    Stage,
    combat::{Combat, Hit, Opponent},
    ground::Ground,
    math::sin_cos,
    mission::{HitEvent, Mission},
    motion::{orientation, product},
    player::Resources,
    projection::Projection,
    random::Random,
};
pub use animation::Particle;
use glam::{Mat4, Vec3};
use std::f32::consts::FRAC_PI_4;
use tenchu_assets::kurenai::effects::Recipe;

#[derive(Debug, Default)]
pub struct Effects {
    pub tasks: Vec<Task>,
    pub wind: Vec3,
    pub paralysis: u8,
    next_id: usize,
}

#[derive(Debug)]
pub struct Task {
    pub kind: u16,
    pub position: Vec3,
    pub velocity: Vec3,
    pub particles: Vec<Particle>,
    rotation: Mat4,
    owner: Option<usize>,
    hit: Option<usize>,
    phase: Phase,
    frames: i32,
    hit_frames: i32,
    landed: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Phase {
    Init,
    Set,
    Play,
    Reset,
    Done,
}

struct Step<'a> {
    recipes: &'a [Recipe],
    ground: Ground<'a>,
    projection: Projection,
    wind: Vec3,
    random: &'a mut Random,
    timer: &'a mut dyn FnMut() -> u16,
    combat: &'a mut Combat,
}

impl Step<'_> {
    fn integer(&mut self, n: i32) -> i32 {
        self.random.integer(n, (self.timer)())
    }
    fn fraction(&mut self) -> f32 {
        self.random.fraction((self.timer)())
    }
}

impl Effects {
    fn create(
        &mut self,
        kind: u16,
        owner: Option<usize>,
        position: Vec3,
        angles: Vec3,
    ) -> &mut Task {
        let mut rotation = orientation(angles, Vec3::ZERO);
        if angles.z.to_bits() != 0 {
            rotation = product(Mat4::from_rotation_z(angles.z), rotation);
        }
        self.tasks.push(Task {
            kind,
            owner,
            position,
            rotation,
            velocity: Vec3::ZERO,
            particles: Vec::new(),
            phase: Phase::Init,
            hit: None,
            frames: 0,
            hit_frames: 0,
            landed: false,
        });
        self.tasks.last_mut().unwrap()
    }

    fn add_hit(&mut self, combat: &mut Combat, position: Vec3, ground: bool) {
        let id = 0x3000000 + self.next_id;
        self.next_id = (self.next_id + 1) & 0xffffff;
        let mut o = Opponent {
            id,
            position,
            radius: if ground { 40. } else { 10. },
            category: 0x2738,
            collision_flags: 4,
            attack_filter: 2,
            owner: combat.players[0].map(|p| p.id),
            ..Default::default()
        };
        o.strike.flags = 0x2604a;
        o.strike.damage = if ground { 50. } else { 15. };
        o.strike.id = combat.next_id();
        combat.targets.push(o);
        self.tasks.last_mut().unwrap().hit = Some(id);
    }

    pub(crate) fn fire_scroll(
        &mut self,
        combat: &mut Combat,
        owner: usize,
        position: Vec3,
        angles: Vec3,
    ) {
        self.create(180, Some(owner), position, angles);
        for i in 0..8 {
            let (s, c) = sin_cos(i as f32 * FRAC_PI_4);
            let velocity = Vec3::new(6. * c, -10., 6. * s);
            for kind in [177, 176, 174] {
                self.create(kind, Some(owner), position, angles).velocity = velocity;
            }
            self.add_hit(combat, position, false);
        }
        self.create(179, Some(owner), position, Vec3::NEG_Y);
    }

    fn impact(&mut self, combat: &mut Combat, position: Vec3) {
        self.create(269, None, position, Vec3::ZERO);
        self.create(270, None, position, Vec3::ZERO).hit_frames = 8;
        self.add_hit(combat, position - Vec3::Y * 50., true);
        self.create(271, None, position, Vec3::ZERO);
        self.create(272, None, position, Vec3::ZERO);
    }
}

impl Task {
    fn delete_hit(&mut self, combat: &mut Combat) {
        if let Some(id) = self.hit.take() {
            combat.targets.retain(|o| o.id != id);
        }
    }

    fn hit_update(&mut self, combat: &mut Combat) {
        let Some(o) = combat.object_mut(self.hit) else {
            return;
        };
        o.strike.hits[0] = Hit::Cylinder {
            center: o.position,
            offset: Vec3::ZERO,
            radius: o.radius,
            height: if self.kind == 174 { -20. } else { -100. },
        };
    }

    fn tick(&mut self, ctx: &mut Step) -> Option<Vec3> {
        let recipe = &ctx.recipes[usize::from(self.kind)];
        if matches!(self.phase, Phase::Init | Phase::Play)
            && ctx
                .combat
                .object(self.owner)
                .is_some_and(|o| o.action_flags2 & 0x801000000 != 0)
        {
            self.phase = Phase::Reset;
            return None;
        }
        match self.phase {
            Phase::Init => self.phase = Phase::Set,
            Phase::Set => {
                for _ in 0..recipe.count.min(16) {
                    let mut particle = Particle::default();
                    particle.setup(ctx, self.kind, self.position, self.rotation, false);
                    self.particles.push(particle);
                }
                self.frames = recipe.duration[1];
                self.phase = Phase::Play;
            }
            Phase::Play => {
                let impact = self.animate(ctx, recipe);
                self.frames -= 1;
                if self.frames <= 0 {
                    self.delete_hit(ctx.combat);
                    self.phase = Phase::Reset;
                }
                return impact;
            }
            Phase::Reset => {
                self.delete_hit(ctx.combat);
                self.phase = Phase::Done;
            }
            Phase::Done => unreachable!(),
        }
        None
    }
}

impl Task {
    fn animate(&mut self, ctx: &mut Step, recipe: &Recipe) -> Option<Vec3> {
        let mut impact = None;
        for (index, p) in self.particles.iter_mut().enumerate() {
            if p.life == 0 {
                continue;
            }
            let active = ctx.projection.billboard(
                p.position,
                p.size.truncate(),
                recipe.rotating.then_some(p.angle),
            );
            if active {
                p.play(self.kind, recipe, ctx.wind);
                if index == 0
                    && let Some(o) = ctx.combat.object_mut(self.hit)
                {
                    match self.kind {
                        174 => o.position = self.position + Vec3::Y * 10.,
                        270 => {
                            self.hit_frames -= 1;
                            if self.hit_frames < 0 {
                                let id = self.hit.take().unwrap();
                                ctx.combat.targets.retain(|o| o.id != id);
                            }
                        }
                        _ => (),
                    }
                }
                match self.kind {
                    174 | 176 | 177 => {
                        let mut restart = index != 0;
                        if index == 0 {
                            self.velocity.y += 0.35;
                            self.position += self.velocity;
                            if self.kind == 174
                                && !self.landed
                                && self.velocity.y >= 0.
                                && p.life % 10 == 0
                            {
                                restart = true;
                                if ctx.ground.height(self.position).y < self.position.y + 10. {
                                    self.landed = true;
                                    impact = Some(self.position);
                                }
                            }
                        }
                        if restart && p.material_ended() {
                            p.setup(ctx, self.kind, self.position, self.rotation, true);
                        }
                        p.velocity *= 0.95;
                        let fraction = p.life as f32 / recipe.duration[0] as f32;
                        if fraction < 0.2 {
                            p.color[3] = (f32::from(p.color[3]) * (fraction / 0.2)) as u8;
                        }
                    }
                    180 => p.velocity *= 0.9,
                    269 | 271 => {
                        let (s, c) = sin_cos(0.15);
                        let d = p.position - self.position;
                        p.position =
                            Vec3::new(c * d.x + s * d.z, d.y, -s * d.x + c * d.z) + self.position;
                    }
                    _ => (),
                }
            }
            p.life -= 1;
        }
        impact
    }
}

impl Mission {
    pub fn tick_particles(
        &mut self,
        stage: &Stage,
        data: &Resources,
        projection: Projection,
        timer: &mut impl FnMut() -> u16,
    ) {
        let effects = &mut self.particles;
        let mut ctx = Step {
            recipes: &data.effects,
            ground: Ground::new(stage),
            projection,
            wind: effects.wind,
            random: &mut self.random,
            timer,
            combat: &mut self.combat,
        };
        for index in (0..effects.tasks.len()).rev() {
            if let Some(position) = effects.tasks[index].tick(&mut ctx) {
                effects.impact(ctx.combat, position);
                self.hit_events.push(HitEvent::GroundEffect {
                    kind: 127,
                    position,
                });
            }
        }
        effects.tasks.retain(|task| task.phase != Phase::Done);
        for task in effects.tasks.iter_mut().rev() {
            task.hit_update(ctx.combat);
        }
    }
}
