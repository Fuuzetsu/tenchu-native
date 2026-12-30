//! Optional history of the settled ground particles. Each effect task has
//! already selected the surface, texture, angle and size on its own tick.
use crate::settings::{Blood, BloodStyle};
use glam::Vec3;
use std::collections::VecDeque;
use tenchu_kurenai::{
    particles::render::{self, Layer, Stain},
    world::World,
};

#[derive(serde::Serialize, serde::Deserialize)]
struct Sample {
    id: u64,
    stamp: Stain,
    born: u32,
}

// Only the small live set needs matching. A retired or cleared mark can
// keep its native task for hundreds of fields without being added again.
#[derive(serde::Serialize, serde::Deserialize)]
struct Live {
    id: u64,
    pool: bool,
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
        self.marks.is_empty() && self.live.is_empty()
    }

    pub fn clear(&mut self) {
        self.marks.clear();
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
        if enabled == [false; 2]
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
            if !enabled[usize::from(stamp.pool)] {
                continue;
            }
            if let Some(index) = old.iter().position(|a| {
                a.pool == stamp.pool && a.position == stamp.position && a.angle == stamp.angle
            }) {
                let live = old.swap_remove(index);
                if let Ok(i) = self.marks.binary_search_by_key(&live.id, |m| m.id)
                    && stamp.opacity() >= self.marks[i].stamp.opacity()
                {
                    self.marks[i].stamp = stamp;
                }
                self.live.push(live);
            } else {
                self.live.push(Live {
                    id: self.next,
                    pool: stamp.pool,
                    position: stamp.position,
                    angle: stamp.angle,
                });
                self.marks.push_back(Sample {
                    id: self.next,
                    stamp,
                    born: field,
                });
                self.next = self.next.wrapping_add(1);
            }
        }
        let limit = Self::limit(blood);
        self.marks.drain(..self.marks.len().saturating_sub(limit));
        if blood.timed_original() {
            self.marks.retain(|m| {
                lifetime(blood, m.stamp.pool).is_none_or(|life| field.wrapping_sub(m.born) < life)
            });
        }
    }

    pub fn visible<'a>(&'a self, blood: &'a Blood) -> impl Iterator<Item = (&'a Stain, f32)> {
        let enabled = layers(blood);
        self.marks
            .iter()
            .rev()
            .take(Self::limit(blood))
            .filter_map(move |m| {
                if !enabled[usize::from(m.stamp.pool)] {
                    return None;
                }
                let alpha = lifetime(blood, m.stamp.pool).map_or(1., |life| {
                    let age = self.field.wrapping_sub(m.born);
                    (life.saturating_sub(age) as f32 / life.min(60) as f32).min(1.)
                });
                (alpha > 0.).then_some((&m.stamp, alpha))
            })
    }
}
