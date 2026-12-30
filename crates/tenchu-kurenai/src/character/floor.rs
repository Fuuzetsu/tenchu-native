use super::Character;
use crate::{
    collision::{Query, Search},
    ground::Ground,
};
use glam::Vec3;
use tenchu_assets::kurenai::collision::Group;

impl Character {
    pub(super) fn floor_on_ground(&mut self, groups: &[Group], ground: &Ground, floor_tick: u32) {
        let enemy = self.control_type != 0;
        if enemy
            && self.offset_partner.is_none()
            && self.movement == Vec3::ZERO
            && self.action_flags2 & 0x200000000000 == 0
            && (self.action_flags2 & 0x4000 == 0 || floor_tick & 15 != 15)
        {
            return;
        }
        let mut position = self.stage_position;
        position.y -= 90.0;
        let query = Query {
            mask: 0x20080,
            exclude: 0,
            player: true,
        };
        self.background_hit = query.search(
            groups,
            position,
            Vec3::Y * 150.0,
            Search::Nearest {
                radius: self.radius,
            },
        );
        let mut has_floor = false;
        let mut correction = 0.0;
        if let Some(contact) = self.background_hit.line {
            let flags = contact.surface(groups).flags;
            if flags & 0x20 != 0 {
                self.flags |= 0x1000;
            }
            if flags & 0x80 != 0 {
                self.action_flags2 |= 0x4000;
            } else {
                self.action_flags2 &= !0x4000;
            }
            if flags & 0x20000 != 0 {
                correction = self.stage_position.y - contact.position.y;
                self.contact_position = contact.position;
                self.ground_type = ((flags >> 8) & 7) as u8;
                has_floor = true;
            }
        }
        position.y += 150.0;
        let altitude = ground.player_altitude(position);
        if altitude.height.y <= position.y {
            self.action_flags2 &= !0x4000;
            // Retail replaces this point even when the object wins the height comparison.
            self.contact_position = self.stage_position;
            self.contact_position.y = altitude.height.y;
            let delta = self.stage_position.y - altitude.height.y;
            if !has_floor || delta > correction {
                correction = delta;
                if let Some(attribute) = altitude.height.attribute {
                    self.ground_type = (attribute as u8) & 7;
                }
            }
            if !has_floor {
                has_floor = true;
                if let Some(normal) = altitude.steep_normal {
                    for (index, axis) in [0, 2].into_iter().enumerate() {
                        let current = &mut self.wall_push[index];
                        let push = normal[axis] * 12.0;
                        if !enemy && *current > 0.0 && push > 0.0 {
                            *current = current.max(push);
                        } else if !enemy && *current < 0.0 && push < 0.0 {
                            *current = current.min(push);
                        } else {
                            *current += push;
                        }
                    }
                    self.action_flags2 |= 0x2000;
                    has_floor = self.action_flags & 8 == 0;
                }
            }
        }
        if super::walls::xz_squared(self.movement) < 100.0 {
            correction = correction.clamp(-10.8, 10.8);
        }
        self.stage_position.y -= correction;
        if !has_floor {
            if self.action_flags2 & 0x20 != 0 || self.life < 1.0 {
                self.action_flags |= 4;
            } else {
                self.action_flags &= !0x40000;
                self.change_action(0x19);
            }
        }
    }
}
