use super::Character;
use crate::{
    collision::{Query, Search},
    ground::Ground,
};
use glam::{Vec2, Vec3};
use tenchu_assets::kurenai::collision::Group;

impl Character {
    pub(crate) fn landing(&mut self, groups: &[Group], ground: &Ground) -> bool {
        let mut probe = self.stage_position;
        let mut distance = 0.0;
        if probe.y > self.previous_stage_position.y {
            distance = probe.y - self.previous_stage_position.y;
            probe.y = self.previous_stage_position.y;
        }
        probe.y -= 60.0;
        let delta = distance + (self.movement.y + 60.0);
        let mut correction = 0.0;
        let mut floor = false;
        let check = if self.action_flags2 & 0x4000000000 != 0 {
            self.action_flags2 & 0x8000000000 != 0
        } else {
            let query = Query {
                mask: 0x20000,
                exclude: 0,
                player: true,
            };
            self.background_hit = query.search(
                groups,
                probe,
                Vec3::Y * delta,
                Search::Nearest {
                    radius: self.radius,
                },
            );
            true
        };
        if check && let Some(hit) = self.background_hit.line {
            let flags = hit.surface(groups).flags;
            if flags & 0x80 != 0 {
                self.action_flags2 |= 0x4000;
            } else {
                self.action_flags2 &= !0x4000;
            }
            self.action_flags2 |= 0x80;
            self.ground_type = ((flags >> 8) & 7) as u8;
            self.contact_position = hit.position;
            correction = hit.position.y - self.stage_position.y;
            floor = true;
        }
        probe.y += delta + correction;
        let altitude = ground.player_altitude(probe);
        let y = altitude.height.y;
        if y <= self.stage_position.y {
            let difference = y - self.stage_position.y;
            if !floor || difference > correction {
                if let Some(normal) = altitude.steep_normal {
                    self.wall_push += Vec2::new(normal.x, normal.z) * 12.0;
                    self.action_flags2 |= 0x2000;
                }
                if altitude.steep_normal.is_none()
                    || super::walls::xz_squared(self.previous_stage_position - self.stage_position)
                        .sqrt()
                        == 0.0
                {
                    self.action_flags2 = (self.action_flags2 | 0x80) & !0x4000;
                    if let Some(attribute) = altitude.height.attribute {
                        self.ground_type = (attribute as u8) & 7;
                    }
                    correction = difference;
                    self.contact_position = self.stage_position.with_y(y);
                }
            }
            floor = true;
        }
        if floor {
            self.stage_position.y += correction;
            self.position.y += correction;
            self.movement.y = 0.0;
        }
        floor
    }
}
