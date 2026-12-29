use super::{Character, Ground, Group};
use crate::{character::ledge::WALL, collision::Search};
use glam::Vec3;

impl Character {
    pub(super) fn ceiling_walls(&mut self, groups: &[Group], ground: &Ground, translation: Vec3) {
        let height = self.height.abs() - 15.0;
        let origin = self.previous_stage_position;
        let position = origin - Vec3::Y * height;
        let destination = position + self.movement.with_y(0.0);
        let mut corrections = self.round_corrections(ground, destination);
        let hits = self.low_wall_contacts(groups, position);
        for h in hits.line.into_iter().chain(
            hits.contacts
                .into_iter()
                .filter(|h| h.distance < self.radius),
        ) {
            let normal = h.normal(groups);
            if normal.y < 0.4 {
                corrections.add(normal * (self.radius - h.distance));
            }
        }
        let correction = corrections.result();
        self.movement.x += correction.x;
        self.movement.z += correction.y;
        let p = origin - Vec3::Y * 15.0;
        let up = Vec3::Y * (-height * 2.0);
        for axis in [0, 2] {
            let step = self.movement[axis];
            if step == 0.0 {
                continue;
            }
            let mut probe = p;
            probe[axis] = (origin[axis] + step) + if step > 0.0 { 50.0 } else { -50.0 };
            if WALL.search(groups, probe, up, Search::Line).line.is_none() {
                self.movement[axis] = 0.0;
            }
        }
        let next = p + self.movement.with_y(0.0);
        if let Some(hit) = WALL.search(groups, next, up, Search::Line).line {
            self.movement.y = hit.position.y - translation.y;
        }
    }
}
