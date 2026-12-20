mod bridge;
pub(crate) use bridge::{request, step};
mod draw;
mod fixed;
mod lists;
mod motion;
pub(crate) use lists::Lists;

use crate::random::Random;
use glam::Vec3;
use motion::{CandleCore, Glow, Layer, Mote, Particle};
use std::collections::BTreeMap;
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Flames {
    tasks: BTreeMap<u32, Task>,
    fixed: Vec<Vec<Vec3>>,
    counts: [i16; 13],
    pub lists: Lists,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Task {
    source: Source,
    flags: u16,
    layers: Layers,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
enum Source {
    Fixed(usize),
    List(usize, bool),
    Campfire(Vec3),
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Layers {
    Candle(Vec<Fire<CandleCore>>),
    Torch(Vec<Fire<[Particle; 8]>>),
    Lantern(Vec<Lantern>),
    Campfire(#[serde(with = "crate::checkpoint::boxed")] Box<[Particle; 64]>),
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
struct Fire<T> {
    fire: [Particle; 8],
    core: T,
    glow: Glow,
    smoke: [Particle; 8],
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
struct Lantern {
    glow: Glow,
    motes: [Mote; 16],
}

impl Task {
    fn campfire(p: Vec3) -> Self {
        Self {
            source: Source::Campfire(p),
            flags: 0,
            layers: Layers::Campfire(Box::new([Particle::default(); 64])),
        }
    }

    fn new(batch: fixed::Batch) -> Result<Self> {
        let capacity = batch.count as usize;
        if capacity > 1024 {
            return Err("Invalid RFD emitter capacity".into());
        }
        let kind = batch.kind;
        let layers = match kind {
            0 => Layers::Candle(vec![Fire::default(); capacity]),
            1 => Layers::Torch(vec![Fire::default(); capacity]),
            2 => Layers::Lantern(vec![Lantern::default(); capacity]),
            _ => return Err("Unknown RFD flame kind".into()),
        };
        let source = if batch.dynamic != 0 {
            Source::List(batch.slot as usize, batch.lit != 0)
        } else {
            Source::Fixed(batch.slot as usize)
        };
        Ok(Self {
            source,
            flags: batch.flags as u16,
            layers,
        })
    }

    fn len(&self) -> usize {
        match &self.layers {
            Layers::Candle(sites) => sites.len(),
            Layers::Torch(sites) => sites.len(),
            Layers::Lantern(sites) => sites.len(),
            Layers::Campfire(_) => 1,
        }
    }

    fn tick(&mut self, positions: &[Vec3], wind: Option<Vec3>, rng: &mut Random) {
        let flags = self.flags;
        for (i, &p) in positions.iter().enumerate() {
            match &mut self.layers {
                Layers::Campfire(particles) => {
                    for f in particles.iter_mut() {
                        f.tick_campfire(p, wind, rng);
                    }
                }
                Layers::Candle(sites) => {
                    let site = &mut sites[i];
                    if flags & 1 != 0 {
                        for f in &mut site.fire {
                            f.tick(Layer::CandleFire, p, wind, rng);
                        }
                    }
                    if flags & 2 != 0 {
                        site.core.tick(p, rng);
                    }
                    if flags & 12 != 0 {
                        site.glow.tick(10, rng);
                    }
                    if flags & 16 != 0 {
                        for s in &mut site.smoke {
                            s.tick(Layer::CandleSmoke, p, wind, rng);
                        }
                    }
                }
                Layers::Torch(sites) => {
                    let site = &mut sites[i];
                    if flags & 1 != 0 {
                        for f in &mut site.fire {
                            f.tick(Layer::TorchFire, p, wind, rng);
                        }
                        for f in &mut site.core {
                            f.tick(Layer::TorchCore, p, wind, rng);
                        }
                    }
                    if flags & 4 != 0 {
                        site.glow.tick(20, rng);
                    }
                    if flags & 16 != 0 {
                        for s in &mut site.smoke {
                            s.tick(Layer::TorchSmoke, p, wind, rng);
                        }
                    }
                }
                Layers::Lantern(sites) => {
                    let site = &mut sites[i];
                    if flags & 4 != 0 {
                        site.glow.tick(
                            if flags & 64 != 0 {
                                15
                            } else if flags & 32 != 0 {
                                20
                            } else {
                                10
                            },
                            rng,
                        );
                    }
                    if flags & 16 != 0 {
                        for m in &mut site.motes {
                            m.tick(p, rng);
                        }
                    }
                }
            }
        }
    }
}
