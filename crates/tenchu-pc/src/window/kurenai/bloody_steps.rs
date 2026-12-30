use super::{Blood, Mark, Sample, Stain, Stains, Vec3, World};
use crate::window::kurenai::tracks::contacts;
use glam::Vec3Swizzles;
use tenchu_assets::kurenai::sequence::Event;

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(in crate::window::kurenai) struct Print {
    pub position: Vec3,
    pub heading: f32,
    pub strength: u8,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Shoe {
    owner: usize,
    definition: u16,
    bone: i16,
    last: Vec3,
    stamped: Vec3,
    left: u8,
}

fn touches(stamp: &Stain, scale: f32, foot: Vec3, landing: bool) -> bool {
    if foot.distance_squared(stamp.position) > stamp.radius(scale).max(24.).powi(2) * 2. {
        return false;
    }
    let [a, b, c, _] = stamp.corners(scale);
    let u = (b - a) * 0.5;
    let v = (c - a) * 0.5;
    let area = u.xz().perp_dot(v.xz());
    if area.abs() < 0.01 {
        return false;
    }
    let delta = foot - stamp.position;
    let x = delta.xz().perp_dot(v.xz()) / area;
    let z = u.xz().perp_dot(delta.xz()) / area;
    if x * x + z * z >= 0.65 {
        return false;
    }
    let height = 1.5 + x * u.y + z * v.y - delta.y;
    (-8.0..=if landing { 24. } else { 10. }).contains(&height)
}

impl Stains {
    pub(super) fn footsteps(&mut self, world: &World, blood: &Blood) {
        if !blood.footprints || !blood.retained_ground() {
            self.wet.clear();
            self.marks.retain(|m| matches!(m.stamp, Mark::Particle(_)));
            return;
        }
        if !world.playing() || world.mission.game.hidden || world.mission.particles.no_blood {
            self.wet.clear();
            return;
        }
        if self.marks.is_empty() && self.wet.is_empty() {
            return;
        }
        let mut previous = std::mem::take(&mut self.wet);
        contacts(world, |unit, water| {
            let c = &unit.actor;
            if water
                || c.life < 1.
                || c.definition == 49
                || !matches!(c.category, 100..10000 | 1..4)
            {
                return;
            }
            for bone in [2, 3] {
                let landing = unit.events.iter().any(|e| {
                    matches!(*e,
                        Event::Foot { kind: 0 | 1 | 10 | 11 | 20 | 21, bone: i } if i == bone
                    )
                });
                let position = unit.model.bone_position(bone as usize);
                let old = previous
                    .iter()
                    .position(|shoe| {
                        shoe.owner == c.id && shoe.definition == c.definition && shoe.bone == bone
                    })
                    .map(|i| previous.swap_remove(i));
                let wet = self.visible(blood).any(|(stamp, alpha)| {
                    alpha >= 0.15
                        && touches(stamp, f32::from(blood.death_size) / 100., position, landing)
                });
                if wet {
                    self.wet.push(Shoe {
                        owner: c.id,
                        definition: c.definition,
                        bone,
                        last: position,
                        stamped: position,
                        left: 8,
                    });
                } else if let Some(mut shoe) = old {
                    if shoe.last.distance_squared(position) > 100. * 100. {
                        continue;
                    }
                    shoe.last = position;
                    if landing && shoe.stamped.distance_squared(position) >= 36. * 36. {
                        self.marks.push_back(Sample {
                            id: self.next,
                            born: self.field,
                            stamp: Mark::Print(Print {
                                position,
                                heading: c.rotation.y,
                                strength: shoe.left,
                            }),
                        });
                        self.next = self.next.wrapping_add(1);
                        shoe.left -= 1;
                        shoe.stamped = position;
                    }
                    if shoe.left > 0 {
                        self.wet.push(shoe);
                    }
                }
            }
        });
    }
}
