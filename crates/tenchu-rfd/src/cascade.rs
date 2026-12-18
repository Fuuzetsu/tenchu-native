//! Stage 4 and 6 cascades and their pools, plus the related prologue rings.
mod bridge;
mod particles;
mod rings;
mod sheet;

use crate::{effects::View, random::Random};
use glam::Vec3;
use particles::Particle;
use rings::{Kind, Rings};
use sheet::Sheet;
use std::collections::HashMap;

#[derive(Clone, Copy)]
struct Source {
    origin: Vec3,
    flow: Vec3,
    height: f32,
}

impl Source {
    fn placements(stage: u32, ayame: bool) -> Vec<Self> {
        let mut out = Vec::new();
        let mut place = |x, y, z, dx, dy, dz, height| {
            out.push(Self {
                origin: Vec3::new(x, y, z),
                flow: Vec3::new(dx, dy, dz),
                height,
            });
        };
        if stage == 4 {
            place(2500., -5330. - 1555., -16611., 0., 20., -30., 1555.);
            for [dx, dz] in [[-30., 30.], [-40., 30.], [-30., 40.]] {
                place(5038., -5330. - 1537., -19903., dx, 20., dz, 1537.);
            }
            if ayame {
                place(12052., -3568. - 3169., -6783., -27., 25., 0., 3169.);
            }
        } else {
            for x in [8142., 7397.] {
                place(x, -2304., -10656., 0., 10., 20., 2155.);
            }
        }
        out
    }
}

#[derive(Default)]
pub(crate) struct Cascades {
    tasks: HashMap<u32, Water>,
}

struct Water {
    origin: Vec3,
    effect: Effect,
}

enum Effect {
    Mist(Box<[Particle; 10]>),
    Spray(Box<[Particle; 15]>),
    Drops(Source, Box<[Particle; 15]>),
    Sheet(Sheet),
    Rings(Rings),
}

impl Water {
    fn in_range(&self, eye: Vec3) -> bool {
        let distance = match &self.effect {
            Effect::Mist(_) | Effect::Spray(_) => 2500.,
            Effect::Sheet(_) | Effect::Drops(..) => 5500.,
            Effect::Rings(r) if r.kind == Kind::Pillar => return true,
            Effect::Rings(_) => 3000.,
        };
        let delta = self.origin - eye;
        (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt() < distance
    }

    fn render(&mut self, view: &mut View, cut: i32, advance: bool, rng: &mut Random) {
        match &mut self.effect {
            Effect::Mist(p) => particles::pool(p.as_mut(), self.origin, true, advance, rng, view),
            Effect::Spray(p) => particles::pool(p.as_mut(), self.origin, false, advance, rng, view),
            Effect::Drops(source, p) => {
                if advance {
                    for point in p.iter_mut() {
                        point.drop(*source, rng);
                    }
                }
                for (i, point) in p.iter().enumerate() {
                    point.draw(view, i, true);
                }
            }
            Effect::Sheet(s) => {
                if advance {
                    s.tick(rng);
                }
                s.draw(view);
            }
            Effect::Rings(r) => {
                if advance {
                    if r.kind == Kind::Fall && cut <= 4 {
                        return;
                    }
                    r.tick(self.origin, rng);
                }
                r.draw(view, cut);
            }
        }
    }
}
