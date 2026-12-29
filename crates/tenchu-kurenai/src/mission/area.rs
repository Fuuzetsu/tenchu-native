//! Priority 20000 character hit tasks. A task enters the collision list
//! immediately, but supplies its first cylinder only when it runs.
use super::Mission;
use crate::{
    Stage,
    character::Character,
    collision::{Query, Search},
    combat::{Combat, Hit, Opponent},
    ground::Ground,
};
use glam::Vec3;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Areas {
    next: usize,
    active: Vec<Area>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Area {
    id: usize,
    frames: i16,
    kind: Kind,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
enum Kind {
    Quake,
    Leaves,
    Paralysis(u8),
}

impl Mission {
    fn area(&mut self, owner: usize, position: Vec3, yaw: f32, frames: i16, kind: Kind) {
        let (category, radius, flags) = match kind {
            Kind::Leaves => (0x2789, 50., 0x22540),
            Kind::Quake => (0x278b, 10., 0x223c0),
            Kind::Paralysis(_) => (0x278b, 65., 0x1022216),
        };
        let id = 0x4000000 + self.areas.next;
        self.areas.next = (self.areas.next + 1) & 0xffffff;
        let mut hit = Opponent {
            id,
            category,
            position,
            yaw,
            radius,
            owner: Some(owner),
            attack_filter: 2,
            collision_flags: if matches!(kind, Kind::Paralysis(_)) {
                4
            } else {
                0
            },
            ..Default::default()
        };
        hit.strike.flags = flags;
        hit.strike.id = self.combat.next_id();
        self.combat.targets.push(hit);
        self.areas.active.push(Area { id, frames, kind });
    }

    pub(crate) fn leaf_hit(&mut self, c: &Character, position: Vec3) {
        self.area(c.id, position, c.rotation.y, c.status_time, Kind::Leaves);
    }

    pub(crate) fn paralysis_hit(&mut self, stage: &Stage, owner: usize, mut position: Vec3) {
        let height = Ground::new(stage).height(position).y;
        position.y -= 50.;
        position.y = Query {
            mask: 0x20000,
            exclude: 0,
            player: true,
        }
        .search(
            &stage.groups,
            position,
            Vec3::Y * (height - position.y),
            Search::Line,
        )
        .line
        .map_or(height, |hit| hit.position.y);
        self.area(owner, position, 0., 30, Kind::Paralysis(0));
        self.particles.paralysis = 0;
    }

    pub(crate) fn earthquake(&mut self, c: &Character, radius: f32, height: f32, frames: i16) {
        // Only character entries have stage positions and action flags.
        let targets = self.combat.targets.len();
        for i in 0..=targets {
            let target = if i == 0 {
                let Some(player) = self.combat.players[0] else {
                    continue;
                };
                player
            } else {
                self.combat.targets[i - 1]
            };
            if target.id == c.id || !target.human() || target.action_flags & 0x10406 != 0 {
                continue;
            }
            let d = c.stage_position - target.stage_position;
            if d.y.abs() < height && (d.x * d.x + d.z * d.z).sqrt() < radius {
                self.area(c.id, target.stage_position, target.yaw, frames, Kind::Quake);
            }
        }
    }

    pub fn tick_area_hits(&mut self, player: &Character, shutdown: bool) {
        let areas = &mut self.areas.active;
        for i in (0..areas.len()).rev() {
            let task = &mut areas[i];
            if shutdown || task.tick(player, &mut self.combat, &mut self.particles.paralysis) {
                task.detach(&mut self.combat);
                areas.remove(i);
            }
        }
    }
}

impl Area {
    fn detach(&self, combat: &mut Combat) {
        combat.targets.retain(|t| t.id != self.id);
    }

    fn tick(&mut self, player: &Character, combat: &mut Combat, signal: &mut u8) -> bool {
        let (radius, height) = match self.kind {
            Kind::Paralysis(0) => {
                self.frames -= 1;
                if self.frames > 0 {
                    return false;
                }
                self.frames = 60;
                self.kind = Kind::Paralysis(1);
                (65., -20.)
            }
            Kind::Paralysis(step @ (1 | 2)) => {
                let contact = step == 1
                    && combat
                        .object(Some(self.id))
                        .is_some_and(|o| o.strike.hit_object == Some(player.id));
                // A contact spends both the search and hold countdowns.
                self.frames -= 1 + i16::from(contact);
                if self.frames < 0 {
                    self.detach(combat);
                    *signal = 2;
                    self.kind = Kind::Paralysis(10);
                    return false;
                }
                if step == 2 || contact {
                    self.kind = Kind::Paralysis(2);
                    if player.action == 0x27 {
                        *signal = 1;
                        self.detach(combat);
                        self.kind = Kind::Paralysis(3);
                    }
                    return false;
                }
                (65., -20.)
            }
            Kind::Paralysis(3) => {
                if player.action != 0x27 {
                    *signal = 2;
                    self.kind = Kind::Paralysis(10);
                }
                return false;
            }
            Kind::Paralysis(_) => return true,
            Kind::Leaves | Kind::Quake => {
                self.frames = self.frames.wrapping_sub(1);
                if self.frames < 0 {
                    return true;
                }
                if matches!(self.kind, Kind::Leaves) {
                    (50., -180.)
                } else {
                    (40., -10.)
                }
            }
        };
        if let Some(o) = combat.object_mut(Some(self.id)) {
            o.strike.hits[0] = Hit::Cylinder {
                center: o.position,
                offset: Vec3::ZERO,
                radius,
                height,
            };
        }
        false
    }
}
