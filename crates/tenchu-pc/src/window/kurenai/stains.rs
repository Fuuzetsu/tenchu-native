//! Optional history of the settled ground particles. Each effect task has
//! already selected the surface, texture, angle and size on its own tick.
#[path = "blood_runoff.rs"]
mod runoff;
#[path = "bloody_steps.rs"]
mod steps;
use crate::settings::{Blood, BloodStyle};
use glam::Vec3;
pub(super) use runoff::Trail;
use std::collections::VecDeque;
pub(super) use steps::Print;
use tenchu_kurenai::{
    particles::render::{self, Layer, Stain},
    world::World,
};

#[derive(serde::Serialize, serde::Deserialize)]
struct Sample {
    id: u64,
    #[serde(deserialize_with = "load_mark")]
    stamp: Mark,
    born: u32,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Mark {
    Particle(Stain),
    Print(Print),
    Smear(Print, f32),
    Water {
        position: Vec3,
        pool: bool,
        #[serde(default)]
        player_pool: bool,
    },
    Runoff(Trail),
}

fn load_mark<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Mark, D::Error> {
    use serde::Deserialize;
    if !d.is_human_readable() {
        return Mark::deserialize(d);
    }
    // Older visual checkpoints stored the particle directly in this field.
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Stored {
        Current(Mark),
        Original(Stain),
    }
    Ok(match Stored::deserialize(d)? {
        Stored::Current(mark) => mark,
        Stored::Original(p) => Mark::Particle(p),
    })
}

impl Mark {
    fn pool(&self) -> bool {
        matches!(self, Self::Particle(m) if m.pool)
    }
}

// Only the small live set needs matching. A retired or cleared mark can
// keep its native task for hundreds of fields without being added again.
#[derive(serde::Serialize, serde::Deserialize)]
struct Live {
    id: u64,
    pool: bool,
    #[serde(default)]
    player_pool: bool,
    position: Vec3,
    angle: f32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Stains {
    marks: VecDeque<Sample>,
    live: Vec<Live>,
    field: u32,
    next: u64,
    enabled: [bool; 2],
    #[serde(default)]
    wet: Vec<steps::Contact>,
    #[serde(default)]
    streams: runoff::Streams,
}

fn in_water(world: &World, position: Vec3) -> bool {
    let floor = tenchu_kurenai::ground::Ground::new(&world.stage).height(position);
    // SSP 126 and 281 settle 1.5 cm above their receiver. Keep bridges
    // and ledges on the object floor even above a flooded grid cell.
    (floor.y - 1.5 - position.y).abs() < 0.1
        && floor.attribute.is_some_and(|id| {
            world
                .stage
                .attributes
                .get(id as u8 as usize)
                .is_some_and(|&attr| super::tracks::water_attribute(world, attr))
        })
}

fn layers(blood: &Blood) -> [bool; 2] {
    [blood.retained_ground(), blood.custom_death(false)]
}

fn lifetime(blood: &Blood, pool: bool) -> Option<u32> {
    let style = if pool { blood.death } else { blood.ground };
    (style != BloodStyle::Modern && blood.timed_original())
        .then_some(u32::from(blood.fade_seconds) * 60)
}

impl Stains {
    pub fn empty(&self) -> bool {
        self.marks.is_empty()
            && self.live.is_empty()
            && self.wet.is_empty()
            && self.streams.flows.is_empty()
    }

    pub fn clear(&mut self) {
        self.marks.clear();
        self.wet.clear();
        self.streams.flows.clear();
    }

    pub fn replaces(&self, layer: Layer, blood: &Blood) -> bool {
        let i = match layer {
            Layer::BloodMark => 0,
            Layer::BloodPool => 1,
            _ => return false,
        };
        self.enabled[i] && layers(blood)[i]
    }

    fn limit(blood: &Blood) -> usize {
        let budget = if blood.memory_mib == 0 {
            usize::MAX
        } else {
            (blood.memory_mib as usize).saturating_mul(1024 * 1024) / std::mem::size_of::<Sample>()
        };
        blood.mark_limit().min(budget)
    }

    pub fn advance(&mut self, world: &World, blood: &Blood) {
        let enabled = layers(blood);
        if enabled != self.enabled || !world.mission.particles.keep_stains() {
            *self = Self::default();
        }
        let field = world.mission.particles.stage.weather_fields();
        if enabled == [false; 2] && !blood.water()
            || !world.mission.particles.keep_stains()
            || world.mission.game.paused
            || self.field == field
        {
            return;
        }
        self.enabled = enabled;
        self.field = field;
        let mut old = std::mem::take(&mut self.live);
        self.live.reserve(old.len());
        for stamp in render::stains(world) {
            let retain = enabled[usize::from(stamp.pool)];
            let water = blood.water() && (!stamp.pool || blood.death != BloodStyle::Off);
            if !retain && !water {
                continue;
            }
            if let Some(index) = old.iter().position(|a| {
                a.pool == stamp.pool
                    && a.player_pool == stamp.player_pool
                    && a.position == stamp.position
                    && a.angle == stamp.angle
            }) {
                let live = old.swap_remove(index);
                if let Ok(i) = self.marks.binary_search_by_key(&live.id, |m| m.id)
                    && let Mark::Particle(old) = &mut self.marks[i].stamp
                    && stamp.opacity() >= old.opacity()
                {
                    *old = stamp;
                }
                self.live.push(live);
            } else {
                let mark = if water && in_water(world, stamp.position) {
                    Mark::Water {
                        position: stamp.position,
                        pool: stamp.pool,
                        player_pool: stamp.player_pool,
                    }
                } else if retain {
                    if !stamp.player_pool || blood.kurenai_player_pools {
                        self.start_stream(world, &stamp, blood);
                    }
                    Mark::Particle(stamp)
                } else {
                    continue;
                };
                self.live.push(Live {
                    id: self.next,
                    pool: stamp.pool,
                    player_pool: stamp.player_pool,
                    position: stamp.position,
                    angle: stamp.angle,
                });
                self.marks.push_back(Sample {
                    id: self.next,
                    stamp: mark,
                    born: field,
                });
                self.next = self.next.wrapping_add(1);
            }
        }
        self.advance_streams(world, blood);
        self.footsteps(world, blood);
        let limit = Self::limit(blood);
        self.marks.drain(..self.marks.len().saturating_sub(limit));
        self.marks.retain(|m| {
            let age = field.wrapping_sub(m.born);
            if let Mark::Water { .. } = m.stamp {
                blood.water() && age < u32::from(blood.water_seconds) * 60
            } else {
                lifetime(blood, m.stamp.pool()).is_none_or(|life| age < life)
            }
        });
    }

    pub fn water(&self, blood: &Blood) -> impl Iterator<Item = (Vec3, bool, u32, u32)> + '_ {
        let duration = u32::from(blood.water_seconds) * 60;
        let pools = blood.death != BloodStyle::Off;
        let heroes = blood.kurenai_player_pools;
        self.marks.iter().filter_map(move |m| {
            let Mark::Water {
                position,
                pool,
                player_pool,
            } = m.stamp
            else {
                return None;
            };
            let age = self.field.wrapping_sub(m.born);
            (age < duration && (!pool || pools) && (!player_pool || heroes)).then_some((
                position,
                pool,
                age,
                m.id as u32,
            ))
        })
    }

    pub fn visible<'a>(&'a self, blood: &'a Blood) -> impl Iterator<Item = (&'a Stain, f32)> {
        self.marks(blood).filter_map(move |(m, alpha)| match m {
            Mark::Particle(p) if !p.player_pool || blood.kurenai_player_pools => Some((p, alpha)),
            _ => None,
        })
    }

    pub fn prints<'a>(
        &'a self,
        blood: &'a Blood,
    ) -> impl Iterator<Item = (Print, Option<f32>, f32)> {
        self.marks(blood).filter_map(move |(m, alpha)| match m {
            Mark::Print(p) if blood.footprints => Some((*p, None, alpha)),
            Mark::Smear(p, length) if blood.smears => Some((*p, Some(*length), alpha)),
            _ => None,
        })
    }

    fn marks<'a>(&'a self, blood: &'a Blood) -> impl Iterator<Item = (&'a Mark, f32)> {
        let enabled = layers(blood);
        self.marks
            .iter()
            .rev()
            .take(Self::limit(blood))
            .filter_map(move |m| {
                if !enabled[usize::from(m.stamp.pool())] {
                    return None;
                }
                let alpha = lifetime(blood, m.stamp.pool()).map_or(1., |life| {
                    let age = self.field.wrapping_sub(m.born);
                    (life.saturating_sub(age) as f32 / life.min(60) as f32).min(1.)
                });
                (alpha > 0.).then_some((&m.stamp, alpha))
            })
    }
}
