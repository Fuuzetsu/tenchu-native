use super::{Character, Corrections, Ground, Query, Search, Vec3};
use crate::Stage;

impl Character {
    pub fn deep_water(&self, stage: &Stage) -> bool {
        if stage.attributes[self.ground_type as usize] != 15 {
            return false;
        }
        let Some(quad) = Ground::new(stage).quad(self.stage_position) else {
            return false;
        };
        if stage.attributes[quad.attribute as u8 as usize] != 15 {
            return false;
        }
        let (min, max) = quad.extents();
        (min - max).abs() < 5.0 && self.stage_position.y - max > -30.0
    }

    pub(super) fn swim_walls(&mut self, stage: &Stage, ground: &Ground) {
        let groups = &stage.groups;
        let destination = self.previous_stage_position + self.movement - Vec3::Y * 60.0;
        self.ground_round(ground, destination);
        let mut bounds = Corrections::default();
        bounds.add(self.movement);
        let origin = self.previous_stage_position - Vec3::Y * 60.0;
        let hits = self.low_wall_contacts(groups, origin);
        let mut contact = false;
        for h in hits.line.into_iter().chain(
            hits.contacts
                .into_iter()
                .filter(|h| h.distance < self.radius),
        ) {
            let n = h.normal(groups);
            bounds.add(n * (self.radius - h.distance));
            self.wall_normal += n;
            contact = true;
        }
        if contact {
            let correction = bounds.result();
            self.movement.x = correction.x;
            self.movement.z = correction.y;
        }
        if self.motion == 0xc3 {
            return;
        }
        let p = origin + self.movement.with_y(0.0) * 8.0;
        let query = Query {
            mask: 0x20000,
            exclude: 0,
            player: true,
        };
        let mut attribute = self.swim_attribute_fallback;
        if let Some(hit) = query.search(groups, p, Vec3::Y * 120.0, Search::Line).line {
            attribute = ((hit.surface(groups).flags >> 8) & 7) as u8;
            if stage.attributes[usize::from(attribute)] != 15 {
                self.movement.x = 0.0;
                self.movement.z = 0.0;
                return;
            }
        }
        if let Some(a) = ground.height(p).attribute {
            attribute = a as u8;
        }
        if stage.attributes[usize::from(attribute)] != 15 {
            self.movement.x = 0.0;
            self.movement.z = 0.0;
        }
    }
}
