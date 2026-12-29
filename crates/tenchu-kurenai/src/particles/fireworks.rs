//! FireWorksStay allocates launch smoke before arming and two independent
//! 100-spark bursts after the item finishes its ascent.
use super::{Effects, Random, Step, Task};
use crate::math::{normalized, sin_cos_degrees, wrap};
use glam::{Vec3, Vec4};
use std::f32::consts::{PI, TAU};

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Firework {
    pub origin: Vec3,
    pub size: f32,
    pub alpha: f32,
    pub angle: f32,
    pub(super) done: bool,
    pub(super) kind: Kind,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(super) enum Kind {
    Launch {
        elapsed: u8,
        speed: f32,
        trail: Vec3,
        smoke: Vec<Smoke>,
    },
    Burst {
        colors: [Vec4; 3],
        sparks: Vec<Spark>,
    },
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Smoke {
    pub position: Vec3,
    pub angle: f32,
    pub size: f32,
    pub alpha: f32,
    pub active: bool,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Spark {
    start: Vec3,
    velocity: Vec3,
    pub frame: i16,
    pub age: f32,
    pub step: f32,
    pub last_age: f32,
}

impl Effects {
    pub(crate) fn launch(
        &mut self,
        origin: Vec3,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) {
        let angle = PI * random.fraction(timer());
        let smoke = (0..6)
            .map(|_| Smoke {
                position: origin,
                angle: PI * random.fraction(timer()),
                size: 10.,
                alpha: 48.,
                active: false,
            })
            .collect();
        self.tasks.push(Task::Firework(Box::new(Firework {
            origin,
            angle,
            size: 300.,
            alpha: 128.,
            done: false,
            kind: Kind::Launch {
                elapsed: 0,
                speed: -50.,
                trail: origin,
                smoke,
            },
        })));
    }
    pub(crate) fn burst(
        &mut self,
        origin: Vec3,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) {
        let outer = [
            [128., 0., 0., 255.],
            [0., 128., 0., 255.],
            [16., 32., 64., 0.],
        ];
        let inner = [
            [32., 32., 148., 0.],
            [148., 16., 148., 255.],
            [64., 120., 16., 0.],
        ];
        for (colors, life, speed, size) in [(outer, 80., 40., 800.), (inner, 100., 20., 100.)] {
            let angle = TAU * random.fraction(timer());
            let sparks = (0..100)
                .map(|_| Spark {
                    start: origin,
                    velocity: Vec3::X * speed,
                    age: 0.,
                    frame: 0,
                    step: 1. / (life + 10. * random.fraction(timer())),
                    last_age: 0.,
                })
                .collect();
            self.tasks.push(Task::Firework(Box::new(Firework {
                origin,
                angle,
                size,
                alpha: 220.,
                done: false,
                kind: Kind::Burst {
                    colors: colors.map(Vec4::from),
                    sparks,
                },
            })));
        }
    }
}

fn mix(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    if t <= 0. {
        a
    } else if t >= 1. {
        b
    } else {
        a * (1. - t) + b * t
    }
}

impl Spark {
    pub(super) fn color([a, b, c]: [Vec4; 3], age: f32, tail: bool) -> Vec4 {
        if age < 0.5 {
            mix(a, b, if tail { age * 2. } else { age })
        } else {
            mix(b, c, 2. * (age - 0.5))
        }
    }
    pub(super) fn position(&self, frame: i16) -> Vec3 {
        let mut distance = 1.;
        let mut speed = 1.;
        for _ in 0..frame {
            speed *= 0.97;
            distance += speed;
        }
        let mut p = self.velocity * distance + self.start;
        let t = f32::from(frame);
        p.y += t * (0.5 * 0.3283 * t);
        p
    }
    fn direction(&mut self, size: f32, ctx: &mut Step) {
        let speed = self.velocity.x;
        let (s, c) = sin_cos_degrees(ctx.integer(360));
        self.velocity.y = speed * s;
        let speed = speed * c;
        let (s, c) = sin_cos_degrees(ctx.integer(360));
        self.velocity.x = speed * s;
        self.velocity.z = speed * c;
        self.start += normalized(self.velocity) * (0.5 * size);
    }
}

impl Firework {
    pub(super) fn tick(&mut self, ctx: &mut Step) {
        match &mut self.kind {
            Kind::Launch {
                elapsed,
                speed,
                trail,
                smoke,
            } => {
                *elapsed += 1;
                // Duration starts at twenty and is decremented before
                // display. The zero-duration callback reports no activity.
                if *elapsed == 20 {
                    self.done = true;
                    return;
                }
                if (*elapsed - 1).is_multiple_of(4) {
                    let p = &mut smoke[usize::from((*elapsed - 1) / 4)];
                    p.position = self.origin;
                    p.active = true;
                }
                self.angle = wrap(self.angle + 8. * (PI / 180.));
                self.origin.y += *speed;
                if *elapsed > 16 {
                    trail.y += *speed;
                } else {
                    self.size *= 0.8;
                }
                *speed += 0.2383;
                self.alpha *= 0.99999;
                for s in smoke.iter_mut().filter(|s| s.active) {
                    s.angle = wrap(s.angle + (PI / 180.) * (4.5 * ctx.fraction()));
                    s.position.y -= 0.217;
                    s.size *= 1.0459;
                    s.alpha *= 0.9767;
                }
                if ctx.in_view(|view| view.project(self.origin).is_some()) {
                    ctx.light(self.origin, [128. / 256. * (0.3 * self.alpha); 3], 800.);
                }
            }
            Kind::Burst { colors, sparks } => {
                if sparks[0].frame == 0 {
                    for p in &mut *sparks {
                        p.direction(self.size, ctx);
                    }
                }
                self.angle = wrap(self.angle + PI / 120.);
                self.size *= 0.958;
                self.alpha *= 0.85;
                self.origin.y += 0.2383 * f32::from(sparks[0].frame);

                let mut last = None;
                for p in sparks {
                    p.last_age = p.age;
                    if p.age < 1. {
                        last = Some(Spark::color(*colors, p.age, false));
                        p.frame += 1;
                        p.age += p.step;
                    }
                }
                if let Some(color) = last {
                    let rgb = color.truncate() * (1. / 256.) * (0.5 * color.w);
                    ctx.light(self.origin, rgb.into(), 2000.);
                }
                // The final active streak still draws on its retirement frame.
                self.done = last.is_none();
            }
        }
    }
}
