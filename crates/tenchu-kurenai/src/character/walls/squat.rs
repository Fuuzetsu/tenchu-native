use super::{Character, Corrections, Ground, Group, Search, normalized, xz_squared};
use crate::character::ledge::{FLOOR, WALL};
use crate::collision::Query;
use glam::Vec3;

impl Character {
    pub(super) fn squat_walls(&mut self, groups: &[Group], ground: &Ground) {
        let origin = self.previous_stage_position;
        let destination = origin + self.movement - Vec3::Y * 60.0;
        self.ground_round(ground, destination);
        let mut corrections = Corrections::default();
        corrections.add(self.movement);
        let horizontal = self.movement.with_y(0.0);
        let range = self.radius + xz_squared(horizontal).sqrt();
        let query = Query {
            player: false,
            ..WALL
        };
        let hits = query.search(
            groups,
            origin - Vec3::Y * 60.0,
            normalized(horizontal) * range,
            Search::Many {
                radius: self.radius,
                capacity: 16,
            },
        );
        for h in hits.line.into_iter().chain(
            hits.contacts
                .into_iter()
                .filter(|h| h.distance < self.radius),
        ) {
            let normal = h.normal(groups);
            corrections.add(normal * (self.radius - h.distance));
            self.wall_normal += normal;
        }
        let movement = corrections.result();
        self.movement.x = movement.x;
        self.movement.z = movement.y;
        for axis in [0, 2] {
            let step = self.movement[axis];
            if step == 0.0 {
                continue;
            }
            let mut position = origin - Vec3::Y * 90.0;
            position[axis] = (origin[axis] + step) + if step > 0.0 { 10.0 } else { -10.0 };
            if FLOOR
                .search(groups, position, Vec3::Y * 150.0, Search::Line)
                .line
                .is_some()
            {
                continue;
            }
            if let Some(quad) = ground.quad(position) {
                let (min, max) = quad.extents();
                if position.y - min < -120.0 || (min - max < -60.0 && min - position.y > -60.0) {
                    self.movement[axis] = 0.0;
                }
            }
        }
    }
}
