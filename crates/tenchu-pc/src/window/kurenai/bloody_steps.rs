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

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct Contact {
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
    fn wet_at(&self, blood: &Blood, position: Vec3, landing: bool) -> bool {
        self.visible(blood).any(|(stamp, alpha)| {
            alpha >= 0.15 && touches(stamp, f32::from(blood.death_size) / 100., position, landing)
        })
    }

    fn push_trace(&mut self, stamp: Mark) {
        self.marks.push_back(Sample {
            id: self.next,
            born: self.field,
            stamp,
        });
        self.next = self.next.wrapping_add(1);
    }

    pub(super) fn footsteps(&mut self, world: &World, blood: &Blood) {
        if !(blood.footprints || blood.smears) || !blood.retained_ground() {
            self.wet.clear();
            self.marks
                .retain(|m| matches!(m.stamp, Mark::Particle(_) | Mark::Water { .. }));
            return;
        }
        if !world.playing() || world.mission.game.hidden || world.mission.particles.no_blood {
            self.wet.clear();
            return;
        }
        if self.marks.is_empty() && self.wet.is_empty() {
            return;
        }
        if !blood.footprints || !blood.smears {
            self.marks.retain(|m| match m.stamp {
                Mark::Print(_) => blood.footprints,
                Mark::Smear(..) => blood.smears,
                _ => true,
            });
        }
        let mut previous = std::mem::take(&mut self.wet);
        contacts(world, |unit, water| {
            let c = &unit.actor;
            if water || c.definition == 49 || !matches!(c.category, 100..10000 | 1..4) {
                return;
            }
            if c.life < 1. {
                if blood.smears {
                    let position = unit.model.bone_position(1);
                    let Some(floor) = world.floor_below(position) else {
                        return;
                    };
                    // The carry animation keeps bone 0 on the ground even
                    // when the body is resting on the player's shoulders.
                    if !(-8.0..=16.0).contains(&(floor.y - position.y)) {
                        return;
                    }
                    let last = previous.iter().find(|track| {
                        track.owner == c.id && track.definition == c.definition && track.bone == 1
                    });
                    let wet = self.wet_at(blood, floor, false);
                    if wet || last.is_some() {
                        let mut track = last.copied().unwrap_or(Contact {
                            owner: c.id,
                            definition: c.definition,
                            bone: 1,
                            last: floor,
                            stamped: floor,
                            left: 0,
                        });
                        if let Some(mark) = track.drag(world, floor, wet) {
                            self.push_trace(mark);
                        }
                        if track.left > 0 {
                            self.wet.push(track);
                        }
                    }
                }
                return;
            }
            if !blood.footprints {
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
                let wet = self.wet_at(blood, position, landing);
                if wet {
                    self.wet.push(Contact {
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
                        self.push_trace(Mark::Print(Print {
                            position,
                            heading: c.rotation.y,
                            strength: shoe.left,
                        }));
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

impl Contact {
    fn drag(&mut self, world: &World, floor: Vec3, wet: bool) -> Option<Mark> {
        use tenchu_kurenai::collision::{Query, Search};
        let delta = floor - self.last;
        let blocked = || {
            Query {
                mask: 0x60000,
                exclude: 0x200000,
                player: false,
            }
            .search(
                &world.stage.groups,
                self.last - Vec3::Y * 2.5,
                delta,
                Search::Line,
            )
            .line
            .is_some()
        };
        if delta.length_squared() > 100. * 100.
            || delta.y.abs() > 20.
            || (delta.length_squared() > 0.01 && blocked())
        {
            self.left = 0;
            return None;
        }
        self.last = floor;
        if wet {
            self.left = 8;
        }
        let path = floor - self.stamped;
        let distance = path.length();
        if distance < 10. || self.left == 0 {
            return None;
        }
        let center = (self.stamped + floor) * 0.5;
        if world
            .floor_below(center)
            .is_none_or(|p| (p.y - center.y).abs() > 5.)
        {
            self.left = 0;
            return None;
        }
        self.stamped = floor;
        let stamp = Print {
            position: center,
            heading: (-path.x).atan2(-path.z),
            strength: self.left,
        };
        self.left -= 1;
        Some(Mark::Smear(stamp, distance * 0.5 + 12.))
    }
}
