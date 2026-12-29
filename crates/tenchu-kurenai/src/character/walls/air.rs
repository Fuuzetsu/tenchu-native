use super::{Character, Corrections, Group, Query, Search, Vec3, normalized, sin_cos, xz_squared};
use crate::collision::Contact;

impl Character {
    fn airborne_contact(&mut self, groups: &[Group], contact: Contact, upper: bool) -> Vec3 {
        let flags = contact.surface(groups).flags;
        if flags & 0x20 != 0 {
            self.flags |= 0x1000;
        }
        if flags & 0x8000 != 0 {
            self.action_flags2 |= 0x20000;
        }
        let normal = contact.normal(groups);
        if upper && normal.y > 0.7 {
            self.ceiling_height = contact.position.y;
            self.action_flags2 |= 0x10000;
        } else {
            self.wall_normal += normal;
        }
        normal
    }

    pub(super) fn sky_move(&mut self, groups: &[Group], position: Vec3) -> bool {
        self.action_flags2 |= 0x4000000000;
        self.wall_normal = Vec3::ZERO;
        let horizontal = self.movement.with_y(0.0);
        let vertical = self.movement.y.abs();
        let (sweep, direction) = if horizontal == Vec3::ZERO {
            let (s, c) = sin_cos(self.rotation.y);
            (self.radius.min(vertical), Vec3::new(-s, 0.0, -c))
        } else {
            (
                xz_squared(horizontal).sqrt().min(vertical) + self.radius,
                normalized(horizontal),
            )
        };
        let mut corrections = Corrections::default();
        corrections.add(self.movement);
        let mut min_y = self.movement.y.min(0.0);
        let mut max_y = self.movement.y.max(0.0);
        let mut touched = false;
        let mut record = |push: Vec3| {
            corrections.add(push);
            min_y = min_y.min(push.y);
            max_y = max_y.max(push.y);
            touched = true;
        };
        let mut probe = position;
        let margin = if self.action_flags & 0x80 != 0 {
            30.0
        } else {
            10.0
        };
        probe.y += (self.radius - self.height.abs()) - margin;
        let mut delta = (direction * sweep).with_y(-20.0);
        let offset = self.radius.max(60.0);
        let height = (position.y - offset) + 1.0;
        if probe.y < height {
            delta.y += probe.y - height;
            probe.y = height;
        }
        let query = Query {
            mask: 0x840000,
            exclude: 0,
            player: true,
        };
        let search = Search::Many {
            radius: self.radius,
            capacity: 16,
        };
        let upper = query.search(groups, probe - direction * 5.0, delta, search);
        let mut destination = probe + self.movement;
        if let Some(hit) = upper.line
            && (hit.distance < self.radius || hit.position.distance(destination) < self.radius)
        {
            // Only the acceptance test uses the distance to destination here.
            let normal = self.airborne_contact(groups, hit, true);
            let push = normal * (self.radius - hit.distance);
            destination += push;
            record(push);
        }
        for hit in upper.contacts {
            if let Some(amount) = penetration(hit, destination, self.radius) {
                record(self.airborne_contact(groups, hit, true) * amount);
            }
        }
        let probe = position - Vec3::Y * offset;
        let delta = Vec3::Y * (offset + self.movement.y).max(sweep);
        let query = Query {
            mask: 0x860000,
            ..query
        };
        let lower = query.search(groups, probe, delta, search);
        let mut destination = probe + self.movement;
        if let Some(hit) = lower.line {
            let flags = hit.surface(groups).flags;
            if flags & 0x20 != 0 {
                self.flags |= 0x1000;
            }
            if let Some(amount) = penetration(hit, destination, self.radius) {
                let push = self.airborne_contact(groups, hit, false) * amount;
                destination += push;
                record(push);
                if flags & 0x20000 != 0 {
                    self.floor_contact = hit.position;
                    self.action_flags2 |= 0x8000000000;
                    self.ground_type = ((flags >> 8) & 7) as u8;
                }
            }
        }
        for &hit in &lower.contacts {
            if let Some(amount) = penetration(hit, destination, self.radius) {
                let normal = self.airborne_contact(groups, hit, false);
                record(normal * amount);
                // The second sweep adds each near normal a second time.
                self.wall_normal += normal;
            }
        }
        self.background_hit = lower;
        if touched {
            let step = corrections.result();
            self.movement = Vec3::new(step.x, min_y + max_y, step.y);
        }
        touched
    }
}

fn penetration(contact: Contact, destination: Vec3, radius: f32) -> Option<f32> {
    let distance = if contact.distance < radius {
        contact.distance
    } else {
        contact.position.distance(destination)
    };
    (distance < radius).then_some(radius - distance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::wall;

    #[test]
    fn lower_sweep_counts_near_normal_twice_without_a_line_hit() {
        let mut group = wall(4.0);
        group.faces.truncate(1);
        group.faces[0].flags = 0x20000;
        let mut actor = Character {
            movement: Vec3::Y,
            radius: 10.0,
            height: -110.0,
            ..Default::default()
        };
        assert!(actor.sky_move(&[group], Vec3::ZERO));
        assert_eq!(actor.wall_normal, -2.0 * Vec3::Z);
        assert_eq!(actor.movement, Vec3::new(0.0, 1.0, -5.0));
        assert_eq!(actor.action_flags2, 0x4000000000);
        assert_eq!(actor.background_hit.contacts.len(), 1);
    }

    #[test]
    fn upward_line_corrects_height_and_caches_ceiling() {
        let mut group = wall(115.0);
        group.faces.truncate(1);
        let face = &mut group.faces[0];
        face.flags = 0x48020;
        face.vertices = face.vertices.map(|[x, y, z]| [x, -z, y]);
        face.normal = Vec3::NEG_Y.into();
        face.sphere.center = [0.0, -115.0, 0.0];
        group.minimum = [-100.0, -115.0, -100.0];
        group.maximum = [100.0, -115.0, 100.0];
        let mut actor = Character {
            movement: Vec3::Y * -15.0,
            radius: 45.0,
            height: -135.0,
            ..Default::default()
        };
        assert!(actor.sky_move(&[group], Vec3::ZERO));
        assert_eq!(actor.ceiling_height, -115.0);
        assert_eq!(actor.action_flags2 & 0x30000, 0x30000);
        assert_ne!(actor.flags & 0x1000, 0);
        assert_eq!(actor.wall_normal, Vec3::ZERO);
    }
}
