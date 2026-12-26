//! Stage 4 and 6 cascades and the prologue waterfall.
mod bridge;
pub(crate) enum SourceKind {
    Stage(u32),
    Basin,
    Crest,
    Pillar(Vec3),
}
pub(crate) enum TrailKind {
    Footsteps,
    Spray(i16),
    Fall(i16),
}
mod particles;
mod prologue;
pub(crate) use prologue::Trails;
mod rings;
mod sheet;

use crate::{effects::View, random::Random};
use glam::Vec3;
use particles::Particle;
use prologue::{Basin, POOL, Pillar, Spray, Stream};
use rings::{Kind, Rings};
use sheet::Sheet;
use std::collections::HashMap;

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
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

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Cascades {
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    tasks: HashMap<u32, Water>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Water {
    origin: Vec3,
    effect: Effect,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Effect {
    Mist(Box<[Particle; 10]>),
    Spray(Box<[Particle; 15]>),
    Drops(Source, Box<[Particle; 15]>),
    Sheet(Sheet),
    Rings(Rings),
    Basin(Basin),
    Stream(Stream),
    Crest(Spray),
    Pillar(Pillar),
}

impl Water {
    fn cinematic(&self) -> bool {
        match &self.effect {
            Effect::Basin(_) | Effect::Stream(_) | Effect::Crest(_) | Effect::Pillar(_) => true,
            Effect::Rings(r) => matches!(r.kind, Kind::Fall | Kind::FallRipple | Kind::Pillar),
            _ => false,
        }
    }

    fn finished(&mut self, end_stage: bool) -> bool {
        match &mut self.effect {
            Effect::Basin(b) if end_stage && !b.ending => {
                b.ending = true;
                false
            }
            Effect::Pillar(p) => end_stage || p.life == 0,
            Effect::Rings(r) => end_stage || r.life == 0,
            _ => end_stage,
        }
    }

    fn in_range(&self, eye: Vec3) -> bool {
        let distance = match &self.effect {
            Effect::Mist(_) | Effect::Spray(_) => 2500.,
            Effect::Sheet(_) | Effect::Drops(..) => 5500.,
            Effect::Rings(r) if r.kind == Kind::Pillar => return true,
            Effect::Rings(_) => 3000.,
            Effect::Basin(_) | Effect::Stream(_) | Effect::Crest(_) | Effect::Pillar(_) => {
                return true;
            }
        };
        let delta = self.origin - eye;
        (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt() < distance
    }

    fn render(&mut self, view: &mut View, cut: i32, advance: bool, rng: &mut Random) {
        match &mut self.effect {
            Effect::Basin(b) => b.run(view, cut, advance, rng),
            Effect::Crest(s) => s.run(view, cut, advance, rng),
            Effect::Stream(s) => {
                if advance {
                    s.tick(rng);
                }
                s.draw(view, cut);
            }
            Effect::Pillar(p) => {
                if advance {
                    p.tick(self.origin, rng);
                }
                p.draw(view);
            }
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
