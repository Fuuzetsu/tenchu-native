//! Particle tasks with gameplay callbacks run at 23000, followed by
//! their projectile hit tasks at 23001. Equal priority runs newest first.
mod animation;
mod arrow;
mod blood;
mod boss;
mod burning;
mod cloth;
mod cyclone;
mod emit;
mod explosion;
mod fireworks;
mod foot;
mod hit;
pub(crate) mod menu;
pub mod render;
mod scene;
pub(crate) use scene::Scene;
pub(crate) mod screen;
mod scrolls;
mod sequence;
pub(crate) use scrolls::Scrolls;
mod stage;
mod status;
mod weather;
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
pub use arrow::{ArrowExplosion, Flare, Layer};
pub use burning::Burning;
pub use explosion::{Blast, Explosion};
pub use fireworks::Firework;
use glam::{Mat4, Vec3};
pub use stage::StageEffects;
use std::f32::consts::FRAC_PI_4;
use tenchu_assets::kurenai::{effects::Recipe, scenery::Light};

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Effects {
    pub stage: StageEffects,
    pub lights: Vec<Light>,
    pub no_blood: bool,
    pub(crate) kill_spark: bool,
    blood: blood::Blood,
    cloths: Vec<cloth::Cloth>,
    cyclone: cyclone::Cyclone,
    pub tasks: Vec<Task>,
    pub wind: Vec3,
    pub paralysis: u8,
    next_id: usize,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum Task {
    Animation(Box<Animation>),
    Arrow(ArrowExplosion),
    Explosion(Explosion),
    Burning(Burning),
    Firework(Box<Firework>),
}

impl Task {
    fn priority(&self) -> u16 {
        match self {
            Self::Animation(a) if matches!(a.kind, 5 | 10 | 11) => 15011,
            Self::Animation(a) if a.floor_layer() => 20000,
            Self::Explosion(a)
                if matches!(
                    a.layer,
                    Blast::Wave | Blast::Reflection | Blast::Ground | Blast::Shadow
                ) =>
            {
                20000
            }
            Self::Arrow(a) if a.layer == Layer::Smoke => 23001,
            _ => 23000,
        }
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Animation {
    track: u8,
    argument: u8,
    direction: Vec3,
    firecracker: Option<(Vec3, u32)>,
    owner_action: Option<(i32, i32)>,
    pub kind: u16,
    pub position: Vec3,
    pub velocity: Vec3,
    pub particles: Vec<Particle>,
    frame: render::Frame,
    rotation: Mat4,
    owner: Option<usize>,
    item: Option<usize>,
    hit: Option<usize>,
    phase: Phase,
    repeating: bool,
    frames: i32,
    bone_index: i32,
    hit_height: f32,
    delay: u16,
    landed: bool,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Phase {
    Init,
    Set,
    Play,
    Reset,
    Done,
}

struct Step<'a> {
    scene: Option<Scene<'a>>,
    kill_spark: bool,
    paralysis: u8,
    spawn_ring: bool,
    cyclone: cyclone::Cyclone,
    events: &'a mut Vec<HitEvent>,
    lights: Vec<Light>,
    fade: &'a mut crate::game::Fade,
    stage: &'a Stage,
    blood_pool: u8,
    practice_reset: bool,
    cutscene: bool,
    items: &'a crate::items::Manager,
    recipes: &'a [Recipe],
    ground: Ground<'a>,
    projection: Projection,
    wind: Vec3,
    random: &'a mut Random,
    timer: &'a mut dyn FnMut() -> u16,
    combat: &'a mut Combat,
}

impl Step<'_> {
    // Passing the visibility check advances animation, including projectile movement.
    fn in_view(&self, test: impl Fn(Projection) -> bool) -> bool {
        test(self.projection)
            || self
                .scene
                .as_ref()
                .and_then(|s| s.partner_view)
                .is_some_and(test)
    }

    fn light(&mut self, position: Vec3, color: [f32; 3], radius: f32) {
        // lightEffectLightSet also accepts count 17. The EE writes one
        // slot past glbLight, which we retain in the candidate sequence.
        if self.lights.len() <= 17 {
            self.lights.push(Light {
                position: position.into(),
                color,
                radius,
                enabled: true,
                mode: 0,
                flags: 0,
            });
        }
    }

    fn animate_light(&mut self, kind: u16, p: &Particle, recipe: &Recipe) {
        let [r, g, b, _] = p.color.map(f32::from);
        let (color, radius) = match kind {
            185 => ([r, g, b], recipe.target_size.maximum[0]),
            95 | 157 => ([4., 2.4, 1.5], 100.),
            100 => ([4., 2., 1.], 60.),
            170 => ([r, g, b], 2500.),
            21 | 32 | 257 | 261 | 64 => ([r, g, b].map(|c| c / 256.), 100.),
            _ => return,
        };
        self.light(p.position, color, radius);
    }

    fn integer(&mut self, n: i32) -> i32 {
        self.random.integer(n, (self.timer)())
    }
    fn fraction(&mut self) -> f32 {
        self.random.fraction((self.timer)())
    }
}

fn rotation(angles: Vec3) -> Mat4 {
    let mut rotation = orientation(angles, Vec3::ZERO);
    if angles.z.to_bits() != 0 {
        rotation = product(crate::math::rotation::z(angles.z), rotation);
    }
    rotation
}

impl Effects {
    /// tnTaskEffectPause still rolls the framebuffer inset while motion
    /// and lifetime counters are frozen. Both host views share that roll.
    pub(crate) fn pause_sprites(
        &mut self,
        view: Projection,
        other: Option<Projection>,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) {
        self.stage.pause_sprites(view, other, random, timer);
        for task in self.tasks.iter_mut().rev() {
            if let Task::Animation(a) = task
                && a.kind == 89
                && a.phase == Phase::Play
                && a.delay == 0
            {
                a.frame.samples.clone_from(&a.particles);
                render::warp(&mut a.frame.samples, view, other, random, timer);
            }
        }
    }

    fn create(
        &mut self,
        kind: u16,
        owner: Option<usize>,
        position: Vec3,
        angles: Vec3,
    ) -> &mut Animation {
        self.tasks.push(Task::Animation(Box::new(Animation {
            track: 0,
            argument: 0,
            direction: angles,
            firecracker: None,
            owner_action: None,
            kind,
            owner,
            item: None,
            position,
            rotation: rotation(angles),
            velocity: Vec3::ZERO,
            particles: Vec::new(),
            frame: render::Frame::default(),
            phase: Phase::Init,
            repeating: false,
            hit: None,
            frames: 0,
            bone_index: -1,
            hit_height: 0.,
            delay: 0,
            landed: false,
        })));
        self.last_animation()
    }

    fn last_animation(&mut self) -> &mut Animation {
        let Some(Task::Animation(task)) = self.tasks.last_mut() else {
            unreachable!()
        };
        task
    }

    fn add_hit(&mut self, combat: &mut Combat, position: Vec3, owner: Option<usize>) {
        let id = 0x3000000 + self.next_id;
        self.next_id = (self.next_id + 1) & 0xffffff;
        let task = self.last_animation();
        let (category, flags, damage, radius, height) = match task.kind {
            174 => (0x2738, 0x2604a, 15., 10., -20.),
            270 => (0x2738, 0x2604a, 50., 40., -100.),
            227 => (10125, 0x22140, 0., 60., 0.),
            239 | 240 => (10126, 0x2604a, 8., 0., 0.),
            _ => unreachable!(),
        };
        let mut o = Opponent {
            id,
            position,
            radius,
            category,
            collision_flags: 4,
            attack_filter: 2,
            owner,
            ..Default::default()
        };
        o.strike.flags = flags;
        o.strike.damage = damage;
        o.strike.id = combat.next_id();
        combat.targets.push(o);
        task.hit = Some(id);
        task.hit_height = height;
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
            self.add_hit(combat, position, Some(owner));
        }
        self.create(179, Some(owner), position, Vec3::NEG_Y);
    }

    fn impact(&mut self, combat: &mut Combat, position: Vec3, owner: Option<usize>) {
        self.create(269, None, position, Vec3::ZERO);
        self.create(270, None, position, Vec3::ZERO).bone_index = 8;
        self.add_hit(combat, position - Vec3::Y * 50., owner);
        self.create(271, None, position, Vec3::ZERO);
        self.create(272, None, position, Vec3::ZERO);
    }
}

impl Animation {
    const MUZZLE_SMOKE_DELAY: u16 = 10;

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
            height: self.hit_height,
        };
    }

    fn initialize(&mut self, p: &mut Particle, ctx: &mut Step, index: usize) {
        p.setup(ctx, self.kind, self.position, self.rotation, false);
        if matches!(self.kind, 215 | 216) {
            // Size and material retain the recipe clocks selected by setup.
            p.life = self.frames;
        }
        if status::pulse(self.kind) {
            p.position = self.status_position();
            p.previous = p.position;
        }
        self.prepare_hit(ctx, index, p);
        if let Some(rgb) = self.dash_tint() {
            p.color[..3].copy_from_slice(&rgb);
        }
        if matches!(self.kind, 2 | 7 | 8 | 13 | 14)
            && let Some(anchor) = self.anchor(ctx, 20)
        {
            p.spray(self.kind, anchor.w_axis.truncate());
        }
    }

    fn tick(&mut self, ctx: &mut Step) -> Option<Vec3> {
        self.frame.samples.clear();
        // A scripted scene suspends the partner's status timers. Keep existing
        // attachments at the same phase without animating a hidden actor.
        if status::tracked(self.kind) && ctx.suspended(self.owner) {
            match self.phase {
                Phase::Init => self.phase = Phase::Reset,
                Phase::Set | Phase::Play => return None,
                _ => (),
            }
        }
        let recipe = &ctx.recipes[usize::from(self.kind)];
        // A pool identifies the fallen actor for presentation. It stays
        // on the ground until slot reuse even if the actor goes away.
        let (flags, action) = ctx.lifetime(self.owner.filter(|_| self.kind != 281));
        if matches!(self.phase, Phase::Set | Phase::Play) && self.status_ended(ctx, flags) {
            self.phase = Phase::Reset;
            return None;
        }
        if matches!(self.phase, Phase::Init | Phase::Play)
            && (self.item_finished(ctx)
                || self.kind == 237 && self.owner.is_some() && action.is_none()
                || flags & 0x801000000 != 0)
        {
            self.phase = Phase::Reset;
            return None;
        }
        match self.phase {
            Phase::Init => {
                if self.kind == 59 {
                    self.owner_action = action;
                }
                self.phase = Phase::Set;
            }
            Phase::Set => {
                self.repeating = recipe.repeat;
                if matches!(self.kind, 165 | 291)
                    && let Some(body) = self.owner.and_then(|id| ctx.attachment(id))
                {
                    self.rotation = body.rotation();
                }
                if self.bone_index >= 0
                    && !matches!(self.kind, 4 | 215 | 216 | 270 | 292 | 325..=328 | 331)
                {
                    self.bone_origin(ctx);
                }
                for index in 0..recipe.count.min(16) {
                    let mut particle = Particle::default();
                    particle.delay = self.phase_delay(ctx, index);
                    self.initialize(&mut particle, ctx, index);
                    self.particles.push(particle);
                }
                if !matches!(self.kind, 215 | 216) {
                    self.frames = recipe.duration[1];
                }
                self.delay = match self.kind {
                    kind if status::pulse(kind) => u16::from(self.argument) * 2,
                    88 => 10,
                    151 | 159 => Self::MUZZLE_SMOKE_DELAY,
                    254 => u16::from(self.argument) * 20,
                    255 => u16::from(self.argument) * 10,
                    154 | 162 => (u16::from(self.argument) + 1) * 6,
                    5 => 25,
                    11 | 247 | 337 => 20,
                    218 => 50,
                    219 => 590,
                    285 | 286 => 16,
                    287 => 13,
                    290 => 24,
                    239 | 240 => 26,
                    _ => 0,
                };
                self.phase = Phase::Play;
            }
            Phase::Play => {
                if self.kind == 59 && self.owner_action != action {
                    self.phase = Phase::Reset;
                    return None;
                }
                if (self.kind == 281 && self.argument == ctx.blood_pool)
                    || (self.kind == 237 && ctx.kill_spark)
                    || (matches!(self.kind, 126 | 127 | 281) && ctx.practice_reset)
                {
                    self.phase = Phase::Reset;
                    return None;
                }
                match self.kind {
                    18 => ctx.light(self.position, [1.; 3], 100.),
                    45 => ctx.light(self.position, [2.4, 2.4, 2.], 100.),
                    59 => {
                        let [r, g, b, a] = self.particles[0].color.map(f32::from);
                        ctx.light(self.position, [r, g, b].map(|c| c / 255. * a / 255.), 100.);
                    }
                    _ => (),
                }
                self.delay = self.delay.saturating_sub(1);
                if self.delay != 0 {
                    return None;
                }
                if self.particles.iter().any(|p| p.delay != 0) {
                    for i in 0..self.particles.len() {
                        if self.particles[i].delay != 0 {
                            self.particles[i].delay -= 1;
                            if self.particles[i].delay == 0 {
                                // Type zero is the expired slot. A late phase still
                                // initializes its zero recipe and replaces maxDuration.
                                if self.particles[i].life == 0 {
                                    self.particles[i].sample(
                                        0,
                                        &ctx.recipes[0],
                                        false,
                                        ctx.random,
                                        ctx.timer,
                                    );
                                    self.frames = 0;
                                    continue;
                                }
                                if self.bone_index >= 0 {
                                    self.bone_origin(ctx);
                                }
                                let mut particle = Particle::default();
                                self.initialize(&mut particle, ctx, i);
                                self.particles[i] = particle;
                                self.frames = recipe.duration[1];
                            }
                        }
                    }
                }
                if matches!(
                    self.kind,
                    6 | 7 | 8 | 20 | 23 | 105..=107 | 236 | 245 | 284 | 285 | 287 | 294
                ) {
                    self.bone_origin(ctx);
                }
                // tnTaskEffectPause runs before tnEffectMove. Retain that
                // pose for both views and redraws between logic frames.
                self.frame.origin = self.position;
                self.frame.samples.clone_from(&self.particles);
                if recipe.primitive == 3 {
                    render::warp(
                        &mut self.frame.samples,
                        ctx.projection,
                        ctx.scene.and_then(|s| s.partner_view),
                        ctx.random,
                        ctx.timer,
                    );
                }
                let impact = self.animate(ctx, recipe);
                if !self.repeating {
                    self.frames -= 1;
                }
                if self.frames <= 0 {
                    self.delete(ctx);
                    self.phase = Phase::Reset;
                }
                return impact;
            }
            Phase::Reset => {
                self.delete(ctx);
                self.phase = Phase::Done;
            }
            Phase::Done => unreachable!(),
        }
        None
    }
}

impl Animation {
    fn move_hit(&mut self, ctx: &mut Step) {
        let Some(id) = self.hit else { return };
        match self.kind {
            174 => {
                if let Some(o) = ctx.combat.object_mut(Some(id)) {
                    o.position = self.position + Vec3::Y * 10.;
                }
                return;
            }
            227 => {
                let rotation = self
                    .owner
                    .and_then(|id| ctx.attachment(id))
                    .map_or(self.rotation, |body| body.rotation());
                if let Some(o) = ctx.combat.object_mut(Some(id)) {
                    o.position = boss::sand_center(self.position, rotation);
                }
                if self.bone_index > 20 {
                    self.hit_height -= 7.;
                }
            }
            239 | 240 => {
                let selected = ctx
                    .random
                    .integer(self.particles.len() as i32, (ctx.timer)())
                    as usize;
                let p = &self.particles[selected];
                if let Some(o) = ctx.combat.object_mut(Some(id)) {
                    o.position = p.position;
                    o.radius = p.size.x / 2.;
                }
                self.hit_height = -30.;
            }
            270 => (),
            _ => unreachable!(),
        }
        self.bone_index -= 1;
        if self.bone_index < 0 {
            self.delete_hit(ctx.combat);
        }
    }

    fn animate(&mut self, ctx: &mut Step, recipe: &Recipe) -> Option<Vec3> {
        let mut impact = None;
        let tint = self.dash_tint();
        for index in 0..self.particles.len() {
            let p = &mut self.particles[index];
            if p.life == 0 && !self.repeating {
                continue;
            }
            let active = ctx.cutscene && status::tracked(self.kind)
                || matches!(
                    self.kind,
                    95 | 100 | 101 | 103 | 218 | 219 | 247 | 251 | 337 | 350 | 351
                )
                || self.kind == 170 && index == 0
                || p.delay == 0
                    && if matches!(self.kind, 5 | 10) {
                        screen::rotated(
                            p,
                            recipe,
                            usize::from(recipe.environment),
                            tenchu_assets::kurenai::ui::Blend::Alpha,
                        )
                        .is_some()
                    } else if self.kind == 11 {
                        true
                    } else if status::attached(self.kind) || self.kind == 245 {
                        ctx.in_view(|view| render::attached_visible(view, p, self.position, recipe))
                    } else if recipe.primitive == 3 {
                        self.frame.samples[index].warp_divisor != 0
                    } else if !matches!(recipe.primitive, 2 | 5 | 6 | 29 | 30) {
                        ctx.in_view(|view| view.particle_range(p.position))
                    } else {
                        ctx.in_view(|view| {
                            view.billboard(
                                p.position,
                                p.size.truncate(),
                                recipe.rotating.then_some(p.angle),
                            )
                        })
                    };
            if active {
                if let Some(rgb) = tint {
                    p.play_tinted(self.kind, recipe, ctx.wind, rgb);
                } else {
                    p.play(self.kind, recipe, ctx.wind);
                }
                if index == 0 {
                    ctx.animate_light(self.kind, p, recipe);
                    self.move_hit(ctx);
                    self.drift();
                    if matches!(self.kind, 218 | 247 | 251 | 337) {
                        self.velocity *= 0.9966;
                        self.position += self.velocity;
                    }
                    if matches!(self.kind, 12 | 215 | 228 | 242 | 325..=328 | 331)
                        || self.kind == 285
                            && recipe.duration[1] - self.particles[0].life <= recipe.count as i32
                    {
                        for i in (1..self.particles.len()).rev() {
                            self.particles[i].position = self.particles[i - 1].position;
                        }
                        self.particles[0].position = if matches!(self.kind, 215 | 325..=328 | 331)
                            && let Some(body) = self.owner.and_then(|id| ctx.attachment(id))
                        {
                            body.bone(self.bone_index as usize).w_axis.truncate()
                        } else {
                            self.position
                        };
                    }
                }
                let p = &mut self.particles[index];
                if matches!(self.kind, 90..=92) {
                    if self.kind == 90 && index == 0 && ctx.paralysis == 1 {
                        ctx.spawn_ring = true;
                        ctx.paralysis = 0;
                    }
                    if ctx.paralysis == 2 {
                        self.repeating = false;
                    }
                    if self.kind == 92 {
                        p.orbit(self.position, -0.1);
                    }
                }
                match self.kind {
                    4 | 207 | 225 => p.wander(ctx.random, ctx.timer),
                    254 | 255 => ctx.cyclone.update(p, index),
                    7 | 8 => {
                        p.position =
                            self.position + crate::math::normalized(p.position - self.position)
                    }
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
                    }
                    269 | 271 | 295 => {
                        let (s, c) = sin_cos(0.15);
                        let d = p.position - self.position;
                        p.position =
                            Vec3::new(c * d.x + s * d.z, d.y, -s * d.x + c * d.z) + self.position;
                    }
                    272 => p.size.y = p.size.x,
                    _ => (),
                }
                if (animation::random_phase(self.kind) || self.kind == 217)
                    && !matches!(self.kind, 174 | 176 | 177)
                    && p.material_ended()
                {
                    if matches!(
                        self.kind,
                        216 | 217 | 248 | 249 | 293 | 343 | 344 | 350 | 351
                    ) {
                        self.bone_origin(ctx);
                    }
                    self.particles[index].setup(ctx, self.kind, self.position, self.rotation, true);
                }
                let p = &mut self.particles[index];
                match self.kind {
                    6 | 20 => p.velocity *= p.life as f32 * 0.2 / recipe.duration[0] as f32 + 0.8,
                    7 | 8 | 11 | 343 | 344 => p.velocity *= 0.8,
                    23 | 105 | 352 | 353 => {
                        let fraction = p.life as f32 / recipe.duration[0] as f32;
                        p.size.x *= fraction * 0.8;
                        p.size.y *= fraction;
                    }
                    2 | 13 | 14 | 128 | 129 | 294 | 341 | 342 | 345 | 346 => p.velocity *= 0.965,
                    180 | 208 | 219 | 239 | 240 | 250 | 286 | 290 | 292 | 340 => p.velocity *= 0.9,
                    82
                    | 84
                    | 86
                    | 95
                    | 174
                    | 176
                    | 177
                    | 181..=184
                    | 188
                    | 190
                    | 193
                    | 205
                    | 207
                    | 224
                    | 225
                    | 227
                    | 232
                    | 236
                    | 217
                    | 218
                    | 246
                    | 252
                    | 347 => p.velocity *= 0.95,
                    4
                    | 96
                    | 97
                    | 163
                    | 110
                    | 111
                    | 233
                    | 175
                    | 178
                    | 254
                    | 255
                    | 274..=278
                    | 291
                    | 293
                    | 295
                    | 296 => p.velocity *= 0.98,
                    _ => (),
                }
                if matches!(
                    self.kind,
                    6 | 20
                        | 23
                        | 105
                        | 106
                        | 107
                        | 207
                        | 208
                        | 224
                        | 225
                        | 293
                        | 294
                        | 82
                        | 90..=92
                        | 93
                        | 94
                        | 99
                        | 174
                        | 176
                        | 177
                        | 187
                        | 188
                        | 189
                        | 190
                        | 193
                        | 205
                        | 84
                        | 284
                        | 286
                        | 287
                        | 295
                        | 296
                        | 340
                        | 247..=249 | 251 | 337
                ) {
                    let fraction = p.life as f32 / recipe.duration[0] as f32;
                    if fraction < 0.2 {
                        p.color[3] = (f32::from(p.color[3]) * (fraction / 0.2)) as u8;
                    }
                }
            }
            let particle = &mut self.particles[index];
            if self.kind == 281 {
                continue;
            }
            particle.life -= 1;
            if particle.life <= 0 && self.repeating {
                if self.kind == 237 {
                    self.bone_origin(ctx);
                }
                self.particles[index].setup(ctx, self.kind, self.position, self.rotation, false);
            }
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
        self.run_particles(stage, data, projection, None, timer);
    }

    pub(crate) fn run_particles(
        &mut self,
        stage: &Stage,
        data: &Resources,
        projection: Projection,
        scene: Option<Scene<'_>>,
        timer: &mut impl FnMut() -> u16,
    ) {
        let partner_bound = self.particles.paralysis == 1 && self.partner_bound();
        let effects = &mut self.particles;
        effects.lights.clear();
        let mut ctx = Step {
            scene,
            kill_spark: effects.kill_spark,
            paralysis: effects.paralysis,
            spawn_ring: false,
            lights: std::mem::take(&mut effects.lights),
            fade: &mut self.game.fade,
            cyclone: effects.cyclone,
            events: &mut self.hit_events,
            stage,
            blood_pool: effects.blood.pool,
            practice_reset: effects.blood.practice_reset,
            cutscene: self.game.cutscene_status & 1 != 0,
            items: &self.items,
            recipes: &data.effects,
            ground: Ground::new(stage),
            projection,
            wind: effects.wind,
            random: &mut self.random,
            timer,
            combat: &mut self.combat,
        };
        for priority in [15011, 20000, 23000, 23001] {
            if priority == 23000 {
                effects.cloths.retain_mut(|c| c.tick(stage, ctx.combat));
            }
            for index in (0..effects.tasks.len()).rev() {
                let task = &mut effects.tasks[index];
                if task.priority() != priority {
                    continue;
                }
                let impact = match task {
                    Task::Animation(a) => a.tick(&mut ctx).map(|pos| (pos, a.owner)),
                    Task::Firework(f) => {
                        f.tick(&mut ctx);
                        None
                    }
                    Task::Burning(b) => {
                        b.tick(&mut ctx);
                        None
                    }
                    Task::Explosion(a) => {
                        let layers = a.tick(&mut ctx);
                        let origin = a.origin;
                        for &layer in layers {
                            effects.blast(origin, layer);
                        }
                        None
                    }
                    Task::Arrow(a) => {
                        a.tick(&mut ctx);
                        None
                    }
                };
                if let Some((position, owner)) = impact {
                    effects.impact(ctx.combat, position, owner);
                    ctx.events.push(HitEvent::GroundEffect {
                        kind: 127,
                        position,
                    });
                }
            }
            // The floor task runs at 20000. Its child enters the same
            // dispatch pass at 23000, before older tasks in that group.
            if priority == 20000 && ctx.spawn_ring {
                let player = scene
                    .and_then(|s| {
                        if partner_bound {
                            s.partner
                        } else {
                            Some(s.player)
                        }
                    })
                    .map(|p| (p.actor.id, p.actor.stage_position))
                    .or_else(|| {
                        ctx.combat.players[usize::from(partner_bound)]
                            .map(|p| (p.id, p.stage_position))
                    });
                if let Some((id, point)) = player {
                    effects.create(92, Some(id), point, Vec3::ZERO);
                }
            }
            if priority == 15011 {
                effects
                    .stage
                    .tick(&self.game.requests, &mut ctx, scene.map(|s| s.display));
            }
            if priority == 23000
                && let Some(scene) = scene
            {
                effects.stage.weather.tick(&mut ctx, scene);
            }
        }
        effects.tasks.retain(|task| match task {
            Task::Animation(a) => a.phase != Phase::Done,
            Task::Arrow(a) => a.remaining >= 0,
            Task::Explosion(a) => !a.done,
            Task::Burning(b) => !b.bones.is_empty(),
            Task::Firework(f) => !f.done,
        });
        for task in effects.tasks.iter_mut().rev() {
            if let Task::Animation(a) = task {
                a.hit_update(ctx.combat);
            }
        }
        effects.lights = ctx.lights;
        effects.paralysis = ctx.paralysis;
        effects.cyclone = ctx.cyclone;
    }
}
