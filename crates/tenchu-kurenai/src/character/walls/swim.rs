use super::{Character, Corrections, Ground, Query, Search, Vec3};
use crate::Stage;

impl Character {
    pub(super) fn water_edge(&mut self, stage: &Stage, ground: &Ground) {
        let check_floor = match tenchu_assets::kurenai::stage_number(stage.episode) {
            Some(2..=4 | 6) => true,
            Some(0 | 1 | 50) => false,
            _ => return,
        };
        if self.action_flags & 0x4000e240 != 0 {
            return;
        }
        let axes = if self.movement.x.abs() >= self.movement.z.abs() {
            [0, 2]
        } else {
            [2, 0]
        };
        let mut attribute = self.edge_attribute_fallback;
        let mut blocked = [false; 3];
        let mut origin = self.previous_stage_position;
        for axis in axes {
            let step = self.movement[axis];
            if step != 0. {
                let mut probe = origin;
                probe[axis] += step + if step > 0. { 30. } else { -30. };
                if let Some(quad) = ground.quad(probe) {
                    attribute = quad.attribute as u8;
                }
                blocked[axis] = stage.attributes[usize::from(attribute)] == 15;
                origin[axis] += step;
            }
        }
        if !blocked[0] && !blocked[2] {
            return;
        }
        if check_floor {
            let landing = self.previous_stage_position + self.movement - Vec3::Y * 90.;
            let query = Query {
                mask: 0x20080,
                exclude: 0,
                player: true,
            };
            if query
                .search(
                    &stage.groups,
                    landing,
                    Vec3::Y * 180.,
                    Search::Nearest {
                        radius: self.radius,
                    },
                )
                .line
                .is_some()
            {
                return;
            }
        }
        for axis in axes {
            if blocked[axis] {
                self.movement[axis] = 0.;
            }
        }
        self.action_flags2 |= 0x200000000000;
    }

    pub fn deep_water(&self, stage: &Stage) -> bool {
        Self::deep_water_at(stage, self.stage_position, self.ground_type)
    }

    pub(crate) fn deep_water_at(stage: &Stage, point: Vec3, ground_type: u8) -> bool {
        if stage.attributes[ground_type as usize] != 15 {
            return false;
        }
        let Some(quad) = Ground::new(stage).quad(point) else {
            return false;
        };
        if stage.attributes[quad.attribute as u8 as usize] != 15 {
            return false;
        }
        let (min, max) = quad.extents();
        (min - max).abs() < 5.0 && point.y - max > -30.0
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
