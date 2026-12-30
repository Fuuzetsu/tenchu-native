//! Presentation-only contacts on the fixed JP terrain. Advance in
//! millimetres like the shared blood effects. Each camera later clips the
//! retained points to the corresponding visible SMP triangles.
use super::{Blood, Mark, Sample, Stain, Stains, World};
use crate::{
    visuals::{
        blood::Runoff,
        surfaces::{GridFace, Hit, Surfaces},
    },
    window::kurenai::{graphics::UNITS, tracks::water_attribute},
};
use glam::Vec3;
use tenchu_kurenai::{
    ground::{Diagonal, Ground, Trace},
    particles::render::spray_segments,
};

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct Trail {
    pub position: Vec3,
    pub normal: Vec3,
    pub radius: f32,
    pub seed: u32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Streams {
    pub flows: Vec<Runoff>,
    #[serde(skip)]
    walls: Option<Box<Surfaces>>,
}

// Include the fixed floor and wall mask used by the projectile search.
// Never attach an enduring trail to the old location of a moving door.
fn receivers(w: &World) -> Box<Surfaces> {
    let faces = w
        .stage
        .groups
        .iter()
        .filter(|g| g.flags == 0)
        .flat_map(|g| &g.faces)
        .filter(|f| f.flags & 0x60000 != 0 && f.flags & 0x200000 == 0)
        .map(|f| GridFace {
            positions: f.vertices.map(|p| Vec3::from(p) * UNITS),
            flags: 0,
        })
        .collect();
    Box::new(Surfaces::with_grid(&[], faces))
}

fn cast(w: &World, walls: &Surfaces, a: Vec3, b: Vec3) -> Option<Hit> {
    let wall = walls.cast(a, b);
    let ground = Ground::new(&w.stage);
    let Trace::Hit { position, normal } = ground.trace(a / UNITS, b / UNITS, Diagonal::Adaptive)
    else {
        return wall;
    };
    let position = position * UNITS;
    if wall.is_some_and(|h| h.position.distance_squared(a) < position.distance_squared(a)) {
        return wall;
    }
    let attr = ground.height(position / UNITS).attribute?;
    if water_attribute(w, *w.stage.attributes.get(attr as u8 as usize)?) {
        return None;
    }
    Some(Hit {
        position,
        normal,
        fraction: position.distance(a) / a.distance(b),
        flags: 0,
    })
}

fn enabled(w: &World, blood: &Blood) -> bool {
    blood.runoff
        && blood.retained_ground()
        && w.playing()
        && !w.mission.game.hidden
        && !w.mission.particles.no_blood
}

impl Stains {
    pub(super) fn start_stream(&mut self, world: &World, stamp: &Stain, blood: &Blood) {
        if !enabled(world, blood) {
            return;
        }
        // tnEffectSetAnimEnd places 126 and 281 vertically on the
        // ground or BOH plane. Restore their exact contact and winding.
        let n = stamp.normal();
        if n == Vec3::ZERO || n.y.abs() > 0.98 || super::in_water(world, stamp.position) {
            return;
        }
        let hit = Hit {
            position: (stamp.position + Vec3::Y * 1.5) * UNITS,
            normal: if n.y > 0. { -n } else { n },
            fraction: 0.,
            flags: 0,
        };
        let radius = stamp.radius(f32::from(blood.death_size) / 100.)
            * UNITS
            * (f32::from(blood.amount) / 100.).sqrt();
        Runoff::start(&mut self.streams.flows, None, hit, radius, self.next as u32);
    }

    pub(super) fn advance_streams(&mut self, world: &World, blood: &Blood) {
        let streams = &mut self.streams;
        if !enabled(world, blood) {
            streams.flows.clear();
            return;
        }
        let mut drops = spray_segments(world).peekable();
        if streams.flows.is_empty() && drops.peek().is_none() {
            return;
        }
        let walls = streams.walls.get_or_insert_with(|| receivers(world));
        let next = &mut self.next;
        let marks = &mut self.marks;
        let field = self.field;
        let mut record = |hit: Hit, radius, seed| {
            marks.push_back(Sample {
                id: *next,
                born: field,
                stamp: Mark::Runoff(Trail {
                    position: hit.position,
                    normal: hit.normal,
                    radius,
                    seed,
                }),
            });
            *next = next.wrapping_add(1);
        };
        // Advance the 30 Hz flow once for both JP fields. A new contact
        // may arrive on either field regardless of display cadence.
        if field.is_multiple_of(2) {
            streams
                .flows
                .retain_mut(|flow| flow.step(None, |a, b| cast(world, walls, a, b), &mut record));
        }
        for (index, [a, b]) in drops.enumerate() {
            let Some(hit) = cast(world, walls, a * UNITS, b * UNITS) else {
                continue;
            };
            let seed = field.wrapping_add(index as u32);
            let radius = blood.drop_radius();
            if Runoff::start(&mut streams.flows, None, hit, radius, seed) {
                record(hit, radius, seed);
            }
        }
    }

    pub(crate) fn trails<'a>(&'a self, blood: &'a Blood) -> impl Iterator<Item = (Trail, f32)> {
        self.marks(blood).filter_map(|(m, alpha)| match m {
            Mark::Runoff(p) => Some((*p, alpha)),
            _ => None,
        })
    }
}
