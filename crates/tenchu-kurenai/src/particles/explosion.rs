//! The bomb creator schedules four waves on successive ticks. Equal
//! priority tasks run newest first, including the two groups of flare lines.
use super::{Effects, Step, Task};
use crate::motion::{product, transform};
use glam::{Mat4, Vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Blast {
    Create(usize),
    Wave,
    Flare,
    Reflection,
    Fires,
    Ground,
    Lines,
    Lines2,
    Smoke,
    Shadow,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Explosion {
    pub layer: Blast,
    pub origin: Vec3,
    phase: u8,
    pub(super) done: bool,
    pub particles: Vec<Spark>,
    pub lines: Vec<Line>,
}

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Spark {
    pub position: Vec3,
    pub velocity: Vec3,
    pub size: f32,
    pub picture: u8,
    pub color: [u8; 4],
    pub remaining: i16,
    pub(super) draw: bool,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Line {
    pub position: [Vec3; 4],
    velocity: [Vec3; 4],
    pub alpha: u8,
    pub remaining: i16,
    pub(super) draw: bool,
}

impl Effects {
    pub(super) fn blast(&mut self, origin: Vec3, layer: Blast) {
        self.tasks.push(Task::Explosion(Explosion {
            layer,
            origin,
            phase: 0,
            done: false,
            particles: Vec::new(),
            lines: Vec::new(),
        }));
    }
}

impl Explosion {
    pub(super) fn tick(&mut self, ctx: &mut Step) -> &'static [Blast] {
        if let Blast::Create(actor) = self.layer {
            // The creator retains a pointer for the four launch ticks.
            if let Some(item) = ctx.items.item(actor) {
                self.origin = if item.code == 0x2745 {
                    item.rocket_position
                } else {
                    item.body.position
                };
            }
            self.phase += 1;
            self.done = self.phase == 4;
            return match self.phase {
                1 => &[Blast::Wave, Blast::Flare, Blast::Reflection],
                2 => &[Blast::Fires],
                3 => &[Blast::Ground, Blast::Lines, Blast::Lines2],
                _ => &[Blast::Smoke, Blast::Shadow],
            };
        }
        if self.phase == 0 {
            self.initialize(ctx);
            self.phase = 1;
        } else if self.phase == 2 || self.layer == Blast::Flare && self.particles[0].remaining == 0
        {
            self.done = true;
            return &[];
        } else {
            self.animate(ctx);
        }
        for p in &mut self.particles {
            p.remaining = (p.remaining - 1).max(0);
        }
        for line in &mut self.lines {
            line.remaining = (line.remaining - 1).max(0);
        }
        // The last render request precedes decrementing the sentinel
        // lifetime. Keep that geometry until the next update.
        let finished = match self.layer {
            Blast::Lines | Blast::Lines2 => self.lines[9].remaining == 0,
            Blast::Fires | Blast::Ground | Blast::Smoke => {
                self.particles.last().unwrap().remaining == 0
            }
            _ => false,
        };
        if finished {
            self.phase = 2;
        }
        &[]
    }

    fn initialize(&mut self, ctx: &mut Step) {
        if matches!(self.layer, Blast::Lines | Blast::Lines2) {
            let second = self.layer == Blast::Lines2;
            let base = if second { 85 } else { 45 };
            for i in 0..10 {
                let t = ctx.integer(10) as i16 + base;
                let remaining = match i {
                    0 => base,
                    9 => base + 10,
                    _ => t,
                };
                self.lines
                    .push(Line::new(self.origin, remaining, second, ctx));
            }
            return;
        }
        let (count, first, last) = match self.layer {
            Blast::Fires => (30, 70, 90),
            Blast::Ground => (7, 95, 115),
            Blast::Smoke => (40, 200, 225),
            _ => (1, 0, 0),
        };
        for _ in 0..count {
            let p = Spark::new(self.origin, self.layer, ctx);
            self.particles.push(p);
        }
        if count > 1 {
            // These slots still consume the random lifetime draw.
            self.particles[0].remaining = first;
            self.particles[count - 1].remaining = last;
        }
        if self.layer == Blast::Fires {
            self.particles.extend_from_within(..30);
        }
    }

    fn animate(&mut self, ctx: &mut Step) {
        for line in &mut self.lines {
            line.tick();
        }
        for i in 0..self.particles.len() {
            if self.layer == Blast::Fires && i >= 30 {
                let mut copy = self.particles[i - 30];
                if copy.remaining < 60 {
                    copy.velocity *= 0.5;
                    copy.position += copy.velocity;
                    self.particles[i] = copy;
                }
                continue;
            }
            let p = &mut self.particles[i];
            match self.layer {
                Blast::Wave => {
                    if p.size > 1. {
                        p.size += 16.;
                    } else if p.size < -1. {
                        p.size -= 16.;
                    }
                    p.color[3] = p.color[3].saturating_sub(8);
                    p.draw = true;
                    self.done = p.remaining == 0;
                }
                Blast::Flare | Blast::Reflection => {
                    if self.layer == Blast::Flare && p.remaining == 30 {
                        ctx.light(self.origin, [2., 1.8, 1.16], 500.);
                    }
                    if p.remaining < 30 {
                        if self.layer == Blast::Flare {
                            p.size += 26.;
                            if p.remaining > 22 {
                                p.size -= 7.;
                            }
                        } else {
                            p.size += 24.;
                        }
                        p.fade(30);
                        p.draw = true;
                    }
                    self.done = p.remaining == 0;
                }
                Blast::Shadow => {
                    if p.remaining < 200 {
                        p.size += ctx.fraction() * 2. + 2.;
                        if p.size > 100. {
                            p.size += 1.;
                        }
                        if p.color[3] <= 1 {
                            p.color[3] = 0;
                        } else if p.remaining % 4 == 0 {
                            p.color[3] -= 1;
                        }
                        p.draw = true;
                    }
                    self.done = p.remaining == 0;
                }
                Blast::Fires if p.remaining < 60 => {
                    p.fire();
                    p.draw = p.remaining % 2 == i as i16 % 2;
                }
                Blast::Ground if p.remaining < 60 => {
                    p.fade(60);
                    p.draw = true;
                }
                Blast::Smoke if p.remaining < 180 => {
                    p.smoke();
                    p.draw = p.remaining % 2 == i as i16 % 2;
                }
                _ => (),
            }
        }
    }
}

impl Spark {
    fn new(origin: Vec3, layer: Blast, ctx: &mut Step) -> Self {
        let mut p = Self {
            position: origin,
            color: [255, 255, 255, 204],
            ..Self::default()
        };
        match layer {
            Blast::Fires => {
                p.position.y -= 10.;
                p.velocity.x = (-0.5 + ctx.fraction()) * 18.;
                p.velocity.z = (-0.5 + ctx.fraction()) * 18.;
                p.velocity.y = (-0.7 + ctx.fraction()) * 18.;
                p.remaining = ctx.integer(30) as i16 + 70;
                p.size = 8.;
                p.color[3] = ctx.integer(10) as u8 + 239;
            }
            Blast::Smoke => {
                p.velocity.x = (-0.5 + ctx.fraction()) * 2.;
                p.velocity.z = (-0.5 + ctx.fraction()) * 2.;
                p.velocity.y = -0.9 + ctx.fraction();
                p.remaining = ctx.integer(35) as i16 + 200;
                p.size = 6. + 10. * ctx.fraction();
                p.color = [8, 8, 8, ctx.integer(20) as u8 + 223];
            }
            Blast::Flare => {
                p.remaining = 40;
                p.size = 16.;
            }
            _ => {
                if layer == Blast::Ground {
                    p.remaining = ctx.integer(40) as i16 + 95;
                }
                p.position.y = ctx.ground.height(origin).y - 5.;
                if p.position.y > 0. && p.position.y < 10. {
                    p.position.y = 0.;
                }
                if layer == Blast::Ground {
                    p.position.x += (-0.5 + ctx.fraction()) * 250.;
                    p.position.z += (-0.5 + ctx.fraction()) * 250.;
                    p.size = 64. + 64. * ctx.fraction();
                    p.color = [255, 176, 99, 204];
                    return p;
                }
                (p.remaining, p.size, p.color) = match layer {
                    Blast::Shadow => (220, 12., [48, 48, 48, 48]),
                    Blast::Reflection => (40, 12., p.color),
                    Blast::Wave => (20, 32., [255, 255, 255, 128]),
                    _ => unreachable!(),
                };
                let height = p.position.y - origin.y;
                if p.position.y < 0. && height != 0. {
                    p.size /= if layer == Blast::Wave {
                        height / 4.
                    } else {
                        height
                    };
                }
            }
        }
        p
    }
    fn fade(&mut self, limit: i16) {
        let a = self.color[3];
        self.color[3] = if self.remaining > limit - 3 {
            a - 5
        } else if a >= 80 {
            a - if limit == 60 { 30 } else { 50 }
        } else {
            a.saturating_sub(if limit == 60 { 2 } else { 7 })
        };
        if self.color[1] > 176 {
            self.color[1] = (f32::from(self.color[1]) - 7.5) as u8;
        }
        if self.color[2] > 99 {
            self.color[2] -= 12;
        }
    }
    fn fire(&mut self) {
        self.velocity.y += 0.2;
        if self.remaining > 44 {
            self.velocity *= 0.92;
        }
        self.position += self.velocity;
        let a = self.color[3];
        self.color[3] = if a > 30 { a - 4 } else { a.saturating_sub(2) };
        if self.color[1] > 136 {
            self.color[1] -= 5;
        }
        if self.color[2] > 79 {
            self.color[2] -= 8;
        }
        self.size += 3.;
        if self.remaining % 7 == 0 && self.picture < 3 {
            self.picture += 1;
        }
    }
    fn smoke(&mut self) {
        self.velocity.y -= 0.05;
        if self.remaining < 177 && self.remaining > 165 {
            self.velocity *= 1.05;
        }
        self.position += self.velocity;
        if self.remaining >= 164 {
            self.size += 2.;
        } else if self.remaining % 3 != 0 {
            self.size += 1.;
        }
        let a = self.color[3];
        if a > 160 {
            self.color[3] -= 1;
        } else if a > 48 {
            self.color[3] -= 4;
        } else if a > 0 && self.remaining % 3 == 0 {
            self.color[3] -= 1;
        }
        if self.remaining % 4 == 0 {
            self.picture = (self.picture + 1) & 3;
        }
    }
}

impl Line {
    fn new(origin: Vec3, remaining: i16, second: bool, ctx: &mut Step) -> Self {
        let x = (-0.5 + ctx.fraction()) * if second { TAU } else { PI };
        let y = (-0.5 + ctx.fraction()) * TAU;
        let z = (-0.5 + ctx.fraction()) * TAU;
        let rotate = |[a, b]: [f32; 2], offset: Vec3| {
            // Both the input vector and the initial translation are the
            // source vertex, including the translation for line velocity.
            let v = Vec3::new(a, b, 0.);
            let mut m = product(crate::math::rotation::x(x), Mat4::from_translation(v));
            m = product(crate::math::rotation::y(y), m);
            if z.to_bits() != 0 {
                m = product(crate::math::rotation::z(z), m);
            }
            m.w_axis += offset.extend(0.);
            transform(m, v.extend(1.)).truncate()
        };
        Self {
            position: [[-16., 0.], [16., 0.], [-32., 10.], [32., 10.]].map(|v| rotate(v, origin)),
            velocity: [[0.8, 3.], [-0.8, 3.], [1.8, 7.], [-1.8, 7.]].map(|v| rotate(v, Vec3::ZERO)),
            remaining,
            alpha: 96,
            draw: false,
        }
    }
    fn tick(&mut self) {
        if self.remaining >= 40 {
            return;
        }
        for (p, v) in self.position.iter_mut().zip(&mut self.velocity) {
            if self.remaining < 27 {
                *v *= 0.8;
            }
            *p += *v;
        }
        self.alpha = if self.alpha > 12 {
            self.alpha - 4
        } else {
            self.alpha.saturating_sub(1)
        };
        self.draw = true;
    }
}
