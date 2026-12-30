use super::{
    Character,
    ledge::{FLOOR, WALL, heading, optional},
    walls::xz_squared,
};
use crate::{
    Stage,
    collision::{Query, Search},
    ground::Ground,
    math::{normalized, wrap},
    motion::Model,
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use tenchu_assets::kurenai::stage_number;

impl Character {
    pub(crate) fn can_climb(&self, stage: &Stage, model: &Model) -> bool {
        if self.control_type != 0 {
            return true;
        }
        let mut position = self.stage_position.with_y(model.bone_position(11).y);
        let height = model.world_bounds[0].y - model.world_bounds[1].y;
        if WALL
            .search(&stage.groups, position, Vec3::Y * height, Search::Line)
            .line
            .is_some()
        {
            return false;
        }
        let mut distance = self.radius + 40.0;
        let direction = heading(self.rotation.y) * -distance;
        position.y = model.translation.y - 60.0;
        if WALL
            .search(&stage.groups, position, direction, Search::Line)
            .line
            .is_some()
        {
            return false;
        }
        let ground = Ground::new(stage);
        let step = normalized(direction) * ground.grid_size();
        while distance >= 0.0 {
            position += step;
            if ground.height(position).y < position.y {
                return false;
            }
            distance -= ground.grid_size();
        }
        true
    }

    fn climb_floor(&mut self, stage: &Stage, model: &Model) {
        let mut position = model.bone_position(23);
        let height = position.y - model.bone_position(1).y;
        position.y = model.bone_position(1).y;
        let mut floor = false;
        let mut correction = 0.0;
        self.background_hit = FLOOR.search(
            &stage.groups,
            position,
            Vec3::Y * (height + 10.0),
            Search::Line,
        );
        if let Some(hit) = self.background_hit.line {
            let flags = hit.surface(&stage.groups).flags;
            if flags & 0x20 != 0 {
                self.flags |= 0x1000;
            }
            if flags & 0x80 != 0 {
                self.action_flags2 |= 0x4000;
            } else {
                self.action_flags2 &= !0x4000;
            }
            if flags & 0x20000 != 0 {
                if hit.distance < height {
                    correction = hit.distance - height;
                }
                self.ground_type = ((flags >> 8) & 7) as u8;
                floor = true;
            }
        }
        position.y += height;
        let altitude = Ground::new(stage).player_altitude(position).height;
        if altitude.y <= position.y {
            self.action_flags2 &= !0x4000;
            let delta = altitude.y - position.y;
            if delta < correction || !floor {
                if let Some(attr) = altitude.attribute {
                    self.ground_type = attr as u8 & 7;
                }
                correction = delta;
            }
        }
        self.movement.y += correction.max(-2.0);
    }

    fn supported(&mut self, stage: &Stage) -> bool {
        let ground = Ground::new(stage);
        if self.ledge.flags & 0x200 != 0 {
            let forward = -heading(self.rotation.y);
            let position = (self.position + forward * 35.0).with_y(self.position.y - 40.0);
            let probe =
                forward * 7.0 + Vec3::Y * 95.0 + forward * (ground.grid_size() - 11.0) + position;
            let height = ground.height(probe).y;
            if !(position.y - 95.0 < height && height < probe.y) {
                return false;
            }
            self.stage_position.y += height - self.position.y;
        }
        if ground.height(self.stage_position).y < self.position.y + 200.0 {
            return false;
        }
        let position = self.stage_position.with_y(self.position.y + 140.0);
        let delta = Vec3::new(0.1, 60.000004, 0.1);
        FLOOR
            .search(&stage.groups, position, delta, Search::Line)
            .line
            .is_none_or(|h| h.position.y >= self.position.y + 200.0)
    }

    pub(crate) fn hanging_floor(&mut self, stage: &Stage, model: &Model) {
        if self.motion == 0x62 {
            self.climb_floor(stage, model);
        } else if self.ledge.flags & 4 != 0 && !self.supported(stage) {
            self.ledge.flags &= !4;
            self.change_action(0x1b);
        }
    }

    fn side_clear(&mut self, stage: &Stage, side: Vec3) -> bool {
        let groups = &stage.groups;
        let range = self.radius + xz_squared(self.movement).sqrt();
        let movement = (side * -range).with_y(-170.0);
        let position = self.previous_stage_position.with_y(self.position.y + 140.0);
        let query = Query {
            player: false,
            ..WALL
        };
        let hits = query.search(
            groups,
            position,
            movement,
            Search::Many {
                radius: self.radius,
                capacity: 16,
            },
        );
        if let Some(hit) = hits.line {
            let n = hit.normal(groups);
            if n.y < 0.6
                || wrap(self.rotation.y - wrap(crate::math::atan2(n.x, n.z))).abs() > FRAC_PI_4
            {
                return false;
            }
        }
        let mut min = Vec3::ZERO;
        let mut max = Vec3::ZERO;
        for hit in hits.contacts {
            let distance = xz_squared(hit.position - position);
            if distance >= range * range {
                continue;
            }
            let normal = hit.normal(groups);
            if normal.y < 0.6 {
                let angle = wrap(crate::math::atan2(normal.x, normal.z));
                let heading = wrap(crate::math::atan2(self.movement.x, self.movement.z));
                if wrap((heading - angle) - PI).abs() < FRAC_PI_4 {
                    return false;
                }
            }
            let push = normal * (self.radius - distance.sqrt());
            min = min.min(push);
            max = max.max(push);
            self.wall_normal += normal;
        }
        self.movement.x += min.x + max.x;
        self.movement.z += min.z + max.z;
        true
    }

    fn follow_wall(
        &mut self,
        stage: &Stage,
        translation: Vec3,
        forward: Vec3,
        side: Vec3,
        angle: f32,
    ) {
        let delta = forward * (self.radius + 80.0);
        let mut position =
            (translation + side * self.radius * 0.8 - forward * 40.0).with_y(translation.y + 30.0);
        let Some(first) = WALL
            .search(&stage.groups, position, delta, Search::Line)
            .line
        else {
            return;
        };
        position += -side * 2.0 * self.radius * 0.8;
        if let Some(second) = WALL
            .search(&stage.groups, position, delta, Search::Line)
            .line
        {
            let line = second.position - first.position;
            self.ledge.goal = wrap(wrap(crate::math::atan2(line.x, line.z)) + angle);
        }
    }

    pub(super) fn hanging_move(&mut self, stage: &Stage, translation: Vec3) {
        if self.movement.x == 0.0 && self.movement.z == 0.0 {
            return;
        }
        self.ledge.flags |= 0x20;
        let angle = if self.motion == 0x60 {
            -FRAC_PI_2
        } else {
            FRAC_PI_2
        };
        let side = heading(wrap(self.rotation.y + angle));
        if !self.side_clear(stage, side) {
            self.movement.x = 0.0;
            self.movement.z = 0.0;
            return;
        }
        let forward = -heading(self.rotation.y);
        let p = self.stage_position;
        let offset = if self.ledge.flags & 0x80 != 0 {
            12.5
        } else if stage_number(stage.episode) == Some(3)
            && p.x > 9150.0
            && p.x < 10000.0
            && p.z > -9900.0
            && p.z < -9500.0
        {
            75.0
        } else {
            25.0
        };
        let position = translation + self.movement + forward * offset - Vec3::Y * 40.0;
        let delta = (forward * 7.0).with_y(90.0);
        if let Some(hit) = FLOOR
            .search(&stage.groups, position, delta, Search::Line)
            .line
        {
            let face = hit.surface(&stage.groups);
            if face.flags & 0x10000 != 0 {
                self.movement.x = 0.0;
                self.movement.z = 0.0;
                self.wall_normal.x = side.x;
                self.wall_normal.z = side.z;
                return;
            }
            self.ledge.flags |= 0x40;
            self.movement.y = if self.ledge.axis {
                0.0
            } else {
                hit.position.y - translation.y
            };
            if optional(face, hit.normal(&stage.groups)) || self.ledge.flags & 0x100 != 0 {
                self.follow_wall(stage, translation, forward, side, angle);
            }
            self.ledge.flags &= !0x200;
        } else {
            self.ledge.flags |= 0x200;
        }
        self.ledge.flags &= !0x100;
    }
}
