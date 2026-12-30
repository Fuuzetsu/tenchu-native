use super::Character;
use crate::{
    combat::{Combat, Hit, Opponent},
    math::{sin_cos, wrap},
};
use glam::Vec3;

impl Character {
    fn body(&self, position: Vec3) -> Hit {
        if self.body_disabled {
            return Hit::None;
        }
        Hit::Cylinder {
            center: position,
            offset: self.body_offset,
            radius: self.radius,
            height: self.height,
        }
    }

    fn priority(&self, player: bool) -> u8 {
        u8::from(self.collision_class == 2) * 2 + u8::from(player)
    }

    pub fn enter_hit_list(&mut self, combat: &mut Combat, player: bool) {
        if self.action_flags2 & 0x1000 == 0 {
            return;
        }
        self.action_flags2 &= !0x1000;
        combat.off_list.remove(&self.id);
        let entry = Opponent {
            id: self.id,
            ..Default::default()
        };
        if player {
            combat.players[0] = Some(entry);
        } else {
            combat.targets.push(entry);
        }
        self.update_contact(combat, player);
    }

    pub(crate) fn paired_actor_id(&self) -> Option<usize> {
        // The damage pointers already identify the partner on the first
        // field, before either callback has installed an offset link.
        // Airborne pairs and double kills can run without a link at all.
        match self.action {
            0x41 if self.life < 1. => self.damage.source,
            // Kumihimo keeps the item as damageSource. The owner is
            // the hero whose attack drives the victim through impact.
            0x47 if self.damage.target_motions == Some(0) => self.damage.owner,
            0x42..=0x47 | 0x4a | 0x4c..=0x4e | 0x50 | 0x52 | 0x54 | 0x56 | 0x58 | 0x5a | 0x69 => {
                if self.damage.source == Some(self.id) {
                    self.damage.target
                } else {
                    self.damage.source
                }
            }
            _ => None,
        }
    }

    pub(crate) fn paired_with(&self, other: &Self) -> bool {
        self.offset_partner == Some(other.id)
            || other.offset_partner == Some(self.id)
            || self.paired_actor_id() == Some(other.id)
            || other.paired_actor_id() == Some(self.id)
    }

    pub fn leave_hit_list(&mut self, combat: &mut Combat, player: bool) {
        // enemy_reset unlinks the hit entry before it releases the model.
        let retiring = !player && self.action_flags2 & 0x1000000 != 0;
        self.unlink_contact(combat, player, retiring);
    }

    pub(crate) fn unlink_contact(&mut self, combat: &mut Combat, player: bool, retain_pose: bool) {
        if self.action_flags2 & 0x1000 != 0 {
            return;
        }
        self.action_flags2 |= 0x1000;
        if !retain_pose {
            combat.poses.remove(&self.id);
        }
        let removed = if player {
            combat.players[0].take()
        } else {
            combat
                .targets
                .iter()
                .position(|t| t.id == self.id)
                .map(|i| combat.targets.remove(i))
        };
        if let Some(mut owner) = removed {
            self.write_contact(&mut owner, player);
            combat.off_list.insert(self.id, owner);
        }
    }

    fn contact<'a>(&self, combat: &'a mut Combat, player: bool) -> Option<&'a mut Opponent> {
        if self.action_flags2 & 0x1000 != 0 {
            return None;
        }
        if player {
            combat.players[0].as_mut()
        } else {
            combat.targets.iter_mut().find(|t| t.id == self.id)
        }
    }

    pub fn update_contact(&self, combat: &mut Combat, player: bool) {
        if self.action_flags2 & 0x1000 != 0 {
            if let Some(object) = combat.off_list.get_mut(&self.id) {
                self.write_contact(object, player);
            }
            return;
        }
        let Some(object) = self.contact(combat, player) else {
            return;
        };
        self.write_contact(object, player);
    }

    pub(crate) fn write_contact(&self, object: &mut Opponent, player: bool) {
        object.id = self.id;
        object.step = self.step;
        object.clash_presses = self.clash.presses;
        object.category = self.category;
        object.definition = self.definition;
        object.motion = self.motion;
        object.action = self.action;
        object.offset_action = self.offset_action;
        object.model_resource = self.model_resource;
        object.position = self.position;
        object.stage_position = self.stage_position;
        object.radius = self.radius;
        object.life = self.life;
        object.chase_exempt = self.chase_exempt;
        object.flags = self.flags;
        object.yaw = self.rotation.y;
        object.priority = self.priority(player);
        object.action_flags = self.action_flags;
        object.action_flags2 = self.action_flags2;
        object.abilities = self.abilities;
        object.body = self.body(self.position);
        object.strike = self.strike;
        object.collision_flags = self.collision_flags;
        object.last_hit = self.last_hit;
        object.hit_confirmed = self.hit_confirmed;
    }

    pub fn read_contact(&mut self, combat: &mut Combat, player: bool) {
        let Some(object) = self.contact(combat, player) else {
            return;
        };
        self.strike.hit_object = object.strike.hit_object;
        self.last_hit = object.last_hit;
        self.hit_confirmed = object.hit_confirmed;
        self.flags = (self.flags & !0x1000000) | (object.flags & 0x1000000);
    }

    fn collide(&mut self, other: &Opponent, position: Vec3, player: bool) {
        let priority = self.priority(player) > other.priority;
        if self.action_flags & 0x48 != 0 {
            if !priority || other.definition != 49 {
                self.movement.x = 0.0;
                self.movement.z = 0.0;
            }
            return;
        }
        let delta = position - self.previous_stage_position;
        if priority {
            let factor = if other.definition == 49 { 0.5 } else { 0.7 };
            self.movement.x -= factor * delta.x;
            self.movement.z -= factor * delta.z;
            return;
        }
        let origin = position - delta.with_y(0.0);
        let v = other.stage_position - origin;
        let radius = other.radius + self.radius;
        let strength = 0.05 * ((v.x * v.x + v.z * v.z) - radius * radius).abs().sqrt();
        let (sin, cos) = sin_cos(wrap(crate::math::atan2(v.x, v.z)));
        let factor = if strength > 0.5 { 0.7 } else { 1.0 };
        for (axis, push) in [(0, strength * -sin), (2, strength * -cos)] {
            if (self.movement[axis] > 0.0 && push > 0.0)
                || (self.movement[axis] < 0.0 && push < 0.0)
            {
                continue;
            }
            self.movement[axis] += 0.8 * push - factor * delta[axis];
        }
    }

    fn enemy_contact<'a>(
        &self,
        combat: &'a mut Combat,
        position: Vec3,
        skip: Option<usize>,
    ) -> Option<&'a mut Opponent> {
        let query = self.body(position);
        let maximum = position.z + self.radius;
        combat
            .targets
            .iter_mut()
            .filter(|t| Some(t.id) != skip && combat.rooms.can_target(self.id, t.id))
            .take_while(|t| t.position.z - t.radius <= maximum)
            .find(|t| query.intersects(t.body))
            .filter(|t| (100..10000).contains(&t.category))
    }

    pub(crate) fn player_bodies(&mut self, combat: &mut Combat, port: u8) {
        self.flags &= !0x3000000;
        if self.flags & 0x40 != 0 {
            return;
        }
        let position = self.movement + self.position;
        if let Some(other) = self.enemy_contact(combat, position, None) {
            self.collide(other, position, port == 0);
            self.flags |= 0x2000000;
            if other.flags & 0x8000000 == 0 {
                other.flags |= 0x1000000;
            }
        }
    }

    pub fn enemy_bodies(&mut self, combat: &mut Combat, object_yaw: f32) {
        self.flags &= !0x3000000;
        if self.flags & 0x40 != 0 {
            return;
        }
        let position = self.movement + self.position;
        if let Some(other) = self.enemy_contact(combat, position, Some(self.id)) {
            self.collide(other, position, false);
            self.flags |= 0x2000000;
            let (id, yaw) = (other.id, other.yaw);
            let other_yaw = combat.poses.get(&id).map_or(yaw, |pose| pose.object_yaw);
            let angle = (other_yaw - object_yaw).abs();
            if (2.7925267..=3.4906585).contains(&angle) {
                self.flags |= 0x4000000;
            } else {
                self.flags &= !0x4000000;
            }
        }
        let query = Hit::Cylinder {
            center: position,
            offset: Vec3::ZERO,
            radius: self.radius,
            height: self.height,
        };
        if let Some(other) = combat.players.iter().flatten().find(|other| {
            other.category != 0
                && combat.rooms.can_target(other.id, self.id)
                && query.intersects(other.body)
                && other.action_flags & 0x80000000000 == 0
        }) {
            self.collide(other, position, false);
            if self.flags & 0x8000000 == 0 || self.action_flags & 0x40000000000 != 0 {
                self.flags |= 0x1000000;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_actors_stop_except_against_definition_49_at_higher_priority() {
        let mut c = Character {
            action_flags: 8,
            movement: Vec3::ONE,
            ..Default::default()
        };
        let mut other = Opponent {
            definition: 49,
            ..Default::default()
        };
        c.collide(&other, Vec3::ONE, true);
        assert_eq!(c.movement, Vec3::ONE);
        c.collide(&other, Vec3::ONE, false);
        assert_eq!(c.movement, Vec3::Y);
        c.action_flags = 0;
        c.movement = Vec3::ONE;
        c.collide(&other, Vec3::ONE, true);
        assert_eq!(c.movement, Vec3::new(0.5, 1.0, 0.5));
        other.definition = 2;
        c.movement = Vec3::ONE;
        c.collide(&other, Vec3::ONE, true);
        assert_eq!(c.movement, Vec3::new(0.3, 1.0, 0.3));
    }

    #[test]
    fn facing_contacts_use_both_animated_headings_before_direction_requests() {
        use std::f32::consts::FRAC_PI_2;
        let mut combat = Combat::default();
        let mut actor = Character {
            id: 1,
            radius: 25.,
            height: -80.,
            ..Default::default()
        };
        let mut other = Character {
            id: 2,
            category: 1000,
            action_flags2: 0x1000,
            position: Vec3::Z * 50.,
            stage_position: Vec3::Z * 50.,
            radius: 25.,
            height: -80.,
            ..Default::default()
        };
        other.enter_hit_list(&mut combat, false);
        combat.poses.entry(other.id).or_default().object_yaw = FRAC_PI_2;
        // Equal stage headings. The root rotations turn them face to face.
        actor.enemy_bodies(&mut combat, -FRAC_PI_2);
        assert_eq!(actor.flags & 0x6000000, 0x6000000);
        actor.enemy_bodies(&mut combat, FRAC_PI_2);
        assert_eq!(actor.flags & 0x6000000, 0x2000000);
    }

    #[test]
    fn moving_away_keeps_that_axis_even_while_the_other_is_corrected() {
        let mut c = Character {
            radius: 25.0,
            movement: Vec3::new(1.0, 0.0, 3.0),
            ..Default::default()
        };
        let other = Opponent {
            stage_position: Vec3::new(-15.0, 0.0, 20.0),
            radius: 25.0,
            ..Default::default()
        };
        c.collide(&other, c.movement, false);
        assert_eq!(c.movement.x, 1.0);
        assert!(c.movement.z < 0.0);
    }
}
