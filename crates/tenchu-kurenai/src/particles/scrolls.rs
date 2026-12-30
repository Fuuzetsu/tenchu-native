//! CreateCutSceneSimpleEffect(53) refreshes three HUD tasks. They run
//! newest first at 15011. The flash on a new digit runs at 15012.
use super::{Particle, screen};
use crate::{audio::Event, mission::Mission};
use glam::Vec3;
use tenchu_assets::kurenai::{
    effects::Recipe,
    ui::{Blend, Quad},
};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Scrolls {
    time: i32,
    count: u32,
    counter: Option<Box<Counter>>,
    flashes: Vec<Flash>,
    pub quads: Vec<Quad>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Counter {
    stage: u8,
    particles: [Particle; 3],
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Flash {
    stage: u8,
    particles: [Particle; 4],
}

fn value(out: &mut Vec<Quad>, p: &Particle, mut count: u32) {
    let Some(([mut x, y], [w, h])) = screen::extents(p) else {
        return;
    };
    for _ in 0..3 {
        let u = (count % 10) as f32 * 14. + 0.5;
        count /= 10;
        x -= 2. * w;
        out.push(
            Quad::rect(
                0,
                [x - w, y - h, x + w, y + h],
                [u, 228.5, u + 14., 256.5],
                p.color,
                Blend::Alpha,
            )
            .glyph(),
        );
        if count == 0 {
            break;
        }
    }
}

impl Scrolls {
    pub(crate) fn refresh(&mut self) {
        if self.time == 0 {
            self.counter = Some(Box::default());
        }
        self.time = 300;
    }

    pub(crate) fn kill(&mut self) {
        self.time = 0;
    }

    pub(crate) fn tick(
        &mut self,
        m: &mut Mission,
        recipes: &[Recipe],
        points: i16,
        timer: &mut impl FnMut() -> u16,
    ) {
        self.quads.clear();
        if let Some(counter) = &mut self.counter {
            for (kind, p) in [300u16, 297, 299].into_iter().zip(&mut counter.particles) {
                let r = &recipes[kind as usize];
                match counter.stage {
                    0 => continue,
                    1 => {
                        p.sample(kind, r, false, &mut m.random, timer);
                        continue;
                    }
                    _ => {}
                }
                if kind == 299 {
                    value(&mut self.quads, p, self.count);
                } else if let Some(q) = screen::billboard(
                    p,
                    r,
                    0,
                    if kind == 300 {
                        Blend::Add
                    } else {
                        Blend::Alpha
                    },
                ) {
                    self.quads.push(q);
                }
                p.play(kind, r, Vec3::ZERO);
                if p.material_ended() {
                    p.sample(kind, r, true, &mut m.random, timer);
                    if kind == 299 && self.count < points as u32 {
                        self.count += 1;
                        self.flashes.push(Flash::default());
                        m.game.sound(Event::Sound(21));
                    }
                }
                let fraction = self.time as f32 / r.duration[0] as f32;
                if fraction < 0.2 {
                    p.color[3] = (f32::from(p.color[3]) * (fraction / 0.2)) as u8;
                }
                if kind == 299 && self.time != 0 {
                    self.time -= 1;
                }
                if self.count < points as u32 {
                    self.time = 300;
                }
            }
            counter.stage = (counter.stage + 1).min(2);
            if self.time == 0 {
                self.counter = None;
            }
        }
        for flash in self.flashes.iter_mut().rev() {
            flash.tick(&recipes[298], m, timer, &mut self.quads);
        }
        self.flashes
            .retain(|flash| flash.stage < 2 || flash.particles.iter().any(|p| p.life > 0));
    }
}

impl Flash {
    fn tick(
        &mut self,
        r: &Recipe,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
        out: &mut Vec<Quad>,
    ) {
        let mut sample = |p: &mut Particle| {
            p.sample(298, r, false, &mut m.random, timer);
            p.position += Vec3::new(-15., 30., 100.);
        };
        match self.stage {
            0 => self.stage = 1,
            1 => {
                for (index, p) in self.particles.iter_mut().enumerate() {
                    p.delay = index as u16 * 2;
                    sample(p);
                }
                self.stage = 2;
            }
            _ => {
                for p in &mut self.particles {
                    if p.delay != 0 {
                        p.delay -= 1;
                        if p.delay == 0 {
                            sample(p);
                        }
                    }
                    if p.life <= 0 {
                        continue;
                    }
                    if p.delay == 0 {
                        if let Some(q) = screen::velocity(p, r, 4, Blend::Add) {
                            out.push(q);
                        }
                        p.play(298, r, Vec3::ZERO);
                    }
                    p.life -= 1;
                }
            }
        }
    }
}
