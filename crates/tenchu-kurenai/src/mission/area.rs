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
    PartnerHold,
    PartnerBound,
}

impl Mission {
    fn area(&mut self, owner: usize, position: Vec3, yaw: f32, frames: i16, kind: Kind) {
        let (category, radius, flags) = match kind {
            Kind::Leaves => (0x2789, 50., 0x22540),
            Kind::Quake => (0x278b, 10., 0x223c0),
            Kind::Paralysis(_) | Kind::PartnerHold | Kind::PartnerBound => (0x278b, 65., 0x1022216),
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
        let players = self.combat.players.len();
        for i in 0..players + self.combat.targets.len() {
            let target = if i < players {
                let Some(player) = self.combat.players[i] else {
                    continue;
                };
                player
            } else {
                self.combat.targets[i - players]
            };
            if target.id == c.id || !target.human() || target.action_flags & 0x10406 != 0 {
                continue;
            }
            let d = c.stage_position - target.stage_position;
            if d.y.abs() < height && (d.x * d.x + d.z * d.z).sqrt() < radius {
                let yaw = self.combat.object_yaw(&target);
                self.area(c.id, target.stage_position, yaw, frames, Kind::Quake);
            }
        }
    }

    pub(crate) fn partner_bound(&self) -> bool {
        self.areas
            .active
            .iter()
            .any(|task| matches!(task.kind, Kind::PartnerBound))
    }

    pub fn tick_area_hits(&mut self, player: &Character, shutdown: bool) {
        self.tick_team_areas(player, None, shutdown)
    }

    pub(crate) fn tick_team_areas(
        &mut self,
        player: &Character,
        partner: Option<&Character>,
        shutdown: bool,
    ) {
        let areas = &mut self.areas.active;
        for i in (0..areas.len()).rev() {
            let task = &mut areas[i];
            if shutdown
                || task.tick(
                    player,
                    partner,
                    &mut self.combat,
                    &mut self.particles.paralysis,
                )
            {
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

    fn tick(
        &mut self,
        player: &Character,
        partner: Option<&Character>,
        combat: &mut Combat,
        signal: &mut u8,
    ) -> bool {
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
            Kind::Paralysis(1 | 2) | Kind::PartnerHold => {
                // attackHitObject is cleared on the next collision pass.
                // Retain the first player hit until that hero leaves 0x27.
                let target = match self.kind {
                    Kind::PartnerHold => partner,
                    Kind::Paralysis(2) => Some(player),
                    _ => {
                        let hit = combat
                            .object(Some(self.id))
                            .and_then(|o| o.strike.hit_object);
                        std::iter::once(player)
                            .chain(partner)
                            .find(|c| Some(c.id) == hit)
                    }
                };
                // A contact spends both the search and hold countdowns.
                let contact = matches!(self.kind, Kind::Paralysis(1)) && target.is_some();
                self.frames -= 1 + i16::from(contact);
                if self.frames < 0 {
                    self.detach(combat);
                    *signal = 2;
                    self.kind = Kind::Paralysis(10);
                    return false;
                }
                if let Some(c) = target {
                    let bound = c.action == 0x27;
                    self.kind = match (c.id == player.id, bound) {
                        (true, false) => Kind::Paralysis(2),
                        (true, true) => Kind::Paralysis(3),
                        (false, false) => Kind::PartnerHold,
                        (false, true) => Kind::PartnerBound,
                    };
                    if bound {
                        *signal = 1;
                        self.detach(combat);
                    }
                    return false;
                }
                (65., -20.)
            }
            Kind::Paralysis(3) | Kind::PartnerBound => {
                let target = if matches!(self.kind, Kind::PartnerBound) {
                    partner
                } else {
                    Some(player)
                };
                if target.is_none_or(|c| c.action != 0x27) {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn fighter(id: usize, x: f32) -> Opponent {
        let position = Vec3::X * x;
        Opponent {
            id,
            category: 1,
            stage_position: position,
            position,
            body: Hit::Sphere {
                center: position - Vec3::Y * 10.,
                radius: 12.,
            },
            ..Default::default()
        }
    }

    #[test]
    fn quake_checks_both_players_before_enemies_and_skips_airborne_targets() {
        let mut m = Mission::new(0, 1);
        let source = Character {
            id: 256,
            ..Default::default()
        };
        m.combat.players = [Some(fighter(0, -125.)), Some(fighter(1, 125.))];
        m.combat.poses.entry(1).or_default().object_yaw = 1.25;
        m.combat.targets.push(fighter(257, 25.));
        m.earthquake(&source, 150., 10., 5);
        assert_eq!(m.combat.targets[2].yaw, 1.25);
        assert_eq!(
            m.combat.targets[1..]
                .iter()
                .map(|o| o.position.x)
                .collect::<Vec<_>>(),
            [-125., 125., 25.]
        );
        m.tick_area_hits(&source, false);
        m.combat.contacts(0);
        assert_eq!(
            m.combat.players.map(|p| p.unwrap().last_hit),
            [Some(0x4000000), Some(0x4000001)]
        );
        m.tick_area_hits(&source, true);
        m.combat.players[0].as_mut().unwrap().action_flags |= 4;
        m.combat.targets.clear();
        m.earthquake(&source, 150., 10., 5);
        assert_eq!(m.combat.targets.len(), 1);
        assert_eq!(m.combat.targets[0].position.x, 125.);
    }

    #[test]
    fn paralysis_follows_the_contact_after_the_heroes_switch_places() {
        let mut m = Mission::new(0, 1);
        let lead = Character {
            action: 0x27,
            ..Default::default()
        };
        let mut partner = Character {
            id: 1,
            action: 1,
            ..Default::default()
        };
        m.combat.players = [Some(fighter(0, -125.)), Some(fighter(1, 0.))];
        m.area(256, Vec3::ZERO, 0., 1, Kind::Paralysis(0));
        m.tick_team_areas(&lead, Some(&partner), false);
        m.combat.contacts(0);
        assert_eq!(m.combat.targets[0].strike.hit_object, Some(1));
        m.tick_team_areas(&lead, Some(&partner), false);
        assert_eq!(m.particles.paralysis, 0);
        assert_eq!(m.areas.active[0].frames, 58);
        m.combat.players = [Some(fighter(0, 0.)), Some(fighter(1, -125.))];
        m.combat.contacts(0);
        assert_eq!(m.combat.targets[0].strike.hit_object, Some(0));
        m.tick_team_areas(&lead, Some(&partner), false);
        assert_eq!(m.particles.paralysis, 0);
        partner.action = 0x27;
        m.tick_team_areas(&lead, Some(&partner), false);
        assert_eq!(m.particles.paralysis, 1);
        assert!(m.combat.targets.is_empty());
        partner.action = 1;
        m.tick_team_areas(&lead, Some(&partner), false);
        assert_eq!(m.particles.paralysis, 2);
        m.tick_team_areas(&lead, Some(&partner), false);
        assert!(m.areas.active.is_empty());
    }
}
