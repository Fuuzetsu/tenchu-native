use super::{Frame, Instance, Streaming};
use crate::{
    combat::{Hit, Opponent},
    math::{sin_cos, wrap},
    mission::{HitEvent, Mission},
    motion::orientation,
};
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::kurenai::{collision::Group, skin::placements};

fn collider(id: usize, position: Vec3, radius: f32, height: f32) -> Opponent {
    Opponent {
        id,
        category: 20000,
        position,
        stage_position: position,
        radius,
        collision_flags: 1,
        body: Hit::Cylinder {
            center: position,
            offset: Vec3::ZERO,
            radius,
            height,
        },
        ..Opponent::default()
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Marker {
    #[serde(skip)]
    pub(super) row: placements::Placement,
    heading: f32,
    index: usize,
    object: Opponent,
    complete: bool,
    turned: bool,
}

impl super::Objects {
    pub(crate) fn remaining_markers(&self) -> impl Iterator<Item = [f32; 2]> + '_ {
        self.markers
            .iter()
            .filter(|marker| !marker.complete)
            .map(|marker| [marker.row.position[0], marker.row.position[2]])
    }
}

impl Marker {
    pub(super) fn new(row: placements::Placement, index: usize, m: &mut Mission) -> Self {
        let object = collider(0x2100000 + index, row.position.into(), 30., -80.);
        m.combat.insert_breakable(object);
        Self {
            heading: row.heading,
            row,
            index,
            object,
            complete: false,
            turned: false,
        }
    }

    pub(super) fn tick(&mut self, f: &mut Frame, m: &mut Mission, stream: &mut Streaming) {
        if self.row.visibility & f.mask == 0 {
            return;
        }
        let scene = f.status & 1 != 0;
        if !self.complete {
            if m.combat.players.iter().flatten().any(|player| {
                player.category < 4
                    && player.action_flags & !0x02000103 == 0
                    && self.object.body.intersects(player.body)
            }) {
                m.combat.breakables.retain(|b| b.id != self.object.id);
                self.complete = true;
                stream.markers_left -= 1;
                m.game.stage_events |= 4 << self.index;
            }
        } else if scene && !self.turned {
            self.turned = true;
            self.heading = wrap(PI + self.heading);
        }
        if !scene {
            f.models.push(self.instance());
        }
    }

    pub(super) fn instance(&self) -> Instance {
        Instance::solid(self.row.model, self.object.position, Vec3::Y * self.heading)
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Fragment {
    source: usize,
    position: Vec3,
    angles: Vec3,
    fall: f32,
    spin: f32,
    alpha: f32,
}

impl Fragment {
    fn tick(&mut self, f: &mut Frame, delay: &mut u8, data: &placements::Breakable) -> bool {
        let p = &data.fragments[self.source];
        if !f.paused {
            let (sin, cos) = sin_cos(p.heading);
            self.position.x += p.speed * sin;
            self.position.z += p.speed * -cos;
            self.position.y += p.vertical_speed + self.fall;
            self.fall += p.gravity;
            self.angles.x = wrap(self.angles.x + p.pitch_rate * self.spin);
            self.angles.y = wrap(self.angles.y + p.yaw_rate * self.spin);
            // The delay belongs to the task. Every active fragment consumes it.
            if *delay == 0 {
                self.alpha -= data.fade_rate;
            } else {
                *delay -= 1;
            }
            if self.position.y > 0. || self.alpha < 0. {
                return false;
            }
        }
        f.models.push(Instance {
            model: p.model,
            matrix: orientation(self.angles, self.position),
            alpha: self.alpha.trunc() / 128.,
        });
        true
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Breakable {
    #[serde(skip)]
    pub(super) data: placements::Breakable,
    group: usize,
    object: Opponent,
    pub(super) visibility: u32,
    event_mask: u32,
    durability: i32,
    cooldown: u8,
    active: bool,
    fragments: Vec<Fragment>,
    fade_delay: u8,
}

impl Breakable {
    pub(super) fn compatible(&self, old: &Self) -> bool {
        self.group == old.group
            && self
                .fragments
                .iter()
                .all(|f| f.source < old.data.fragments.len())
    }

    pub(super) fn new(data: placements::Breakable, g: &Group, group: usize) -> Self {
        let object = collider(0x2000000 + group, g.origin.into(), data.radius, data.height);
        let event = u32::from(g.index >> 8);
        Self {
            group,
            object,
            visibility: 1u32.wrapping_shl(u32::from(g.index & 255)),
            event_mask: if event == 0 {
                0
            } else {
                1u32.wrapping_shl(event - 1)
            },
            durability: data.durability,
            data,
            cooldown: 0,
            active: false,
            fragments: Vec::new(),
            fade_delay: 90,
        }
    }

    fn body_attack(&self, m: &Mission) -> bool {
        let query = self.object.body;
        let attack = |p: &Opponent| p.action_flags & 0x800004 == 0x800004;
        if m.combat
            .players
            .iter()
            .flatten()
            .any(|player| player.category < 4 && attack(player) && query.intersects(player.body))
        {
            return true;
        }
        let max_z = self.object.position.z + self.object.radius;
        m.combat
            .targets
            .iter()
            .take_while(|p| p.position.z - p.radius <= max_z)
            .find(|p| query.intersects(p.body))
            .is_some_and(|p| (1000..10000).contains(&p.category) && attack(p))
    }

    fn hit(&mut self, m: &Mission) -> bool {
        let flags = self.data.flags;
        let strike = m
            .combat
            .object(Some(self.object.id))
            .filter(|b| b.hit_confirmed != 0)
            .and_then(|b| m.combat.object(b.last_hit))
            .map_or(0, |p| p.strike.flags & 0x3f);
        let (damage, destroy) = match strike {
            1..=13 | 15 | 18 | 22 => (0x10, 0x80),
            17 => (8, 0x40),
            _ => (0, 0),
        };
        if flags & damage != 0 {
            self.durability -= 1;
        } else if flags & destroy != 0 {
            self.durability = 0;
        } else if flags & 0x24 != 0 && self.body_attack(m) {
            if flags & 0x20 != 0 {
                self.durability = 0;
            } else {
                self.durability -= 1;
            }
        } else {
            return false;
        }
        true
    }

    fn remove(&mut self, m: &mut Mission) {
        m.combat.breakables.retain(|b| b.id != self.object.id);
        self.active = false;
    }

    fn shatter(&mut self, groups: &mut [Group], m: &mut Mission, timer: &mut impl FnMut() -> u16) {
        groups[self.group].flags |= 0x10;
        self.remove(m);
        let def = &self.data;
        let position = self.object.position;
        for (source, data) in def.fragments.iter().enumerate() {
            self.fragments.push(Fragment {
                source,
                position: position + Vec3::from(data.offset),
                angles: Vec3::ZERO,
                fall: 0.,
                spin: if m.random.integer(2, timer()) == 0 {
                    -1.
                } else {
                    1.
                },
                alpha: 128.,
            });
        }
        if def.flags & 0x1000 != 0 {
            m.hit_events
                .push(HitEvent::GroundEffect { kind: 44, position });
        }
        if def.flags & 3 != 0 {
            m.hit_events.push(HitEvent::Noise {
                position,
                range_squared: def.noise_range_squared,
                kind: if def.flags & 1 != 0 { 1 } else { 2 },
                difficulty: 7,
            });
        }
        m.stage_sound(i32::from(def.break_sound), position);
        m.game.stage_events |= self.event_mask;
    }

    pub(super) fn tick(
        &mut self,
        f: &mut Frame,
        groups: &mut [Group],
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        // Fragments continue after the parent leaves the visibility set.
        self.fragments
            .retain_mut(|piece| piece.tick(f, &mut self.fade_delay, &self.data));
        if self.visibility & f.mask == 0 {
            if !f.paused && self.active {
                self.remove(m);
            }
            return;
        }
        if !f.paused {
            self.cooldown = self.cooldown.saturating_sub(1);
            if self.cooldown == 0 && self.durability > 0 && self.hit(m) {
                if self.durability <= 0 {
                    self.shatter(groups, m, timer);
                } else {
                    m.stage_sound(i32::from(self.data.hit_sound), self.object.position);
                }
                self.cooldown = 60;
            }
            if self.active {
                if let Some(b) = m.combat.object_mut(Some(self.object.id)) {
                    b.last_hit = None;
                }
            } else if self.durability > 0 {
                m.combat.insert_breakable(self.object);
                self.active = true;
            }
        }
        // Keep the intact model for one last frame while pieces are created.
        f.models.extend(self.instance());
        if !f.paused && self.durability == 0 {
            self.durability = -1;
        }
    }

    pub(super) fn instance(&self) -> Option<Instance> {
        let model = if self.durability < 0 {
            self.data.broken_model?
        } else {
            self.data.model
        };
        Some(Instance::solid(model, self.object.position, Vec3::ZERO))
    }
}
